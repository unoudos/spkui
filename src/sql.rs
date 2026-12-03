//! SQLite integrado (feature `sql`): `__spkui.invoke('sqlOpen' | 'sqlExec' | 'sqlQuery' | 'sqlClose' | 'sqlPing', …)`.
//! Una base por nombre en la carpeta de datos (`Options::data_dir`). Una sentencia por llamada.
//! params: null | número | texto | bool | `{ "$blob": base64 }`.
use crate::{command, json, Value};
use rusqlite::{types::{Value as SqlVal, ValueRef}, Connection};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

struct Dbs {
    next: i64,
    dir: PathBuf,
    open: HashMap<i64, Connection>,
}
static DBS: Mutex<Option<Dbs>> = Mutex::new(None);

/// Registra los comandos sql* y fija la carpeta de las bases (la crea al abrir la primera).
pub fn init(dir: Option<PathBuf>) {
    let dir = dir.unwrap_or_else(|| PathBuf::from("."));
    if let Ok(mut g) = DBS.lock() {
        match g.as_mut() {
            Some(d) => d.dir = dir,
            None => *g = Some(Dbs { next: 1, dir, open: HashMap::new() }),
        }
    }
    for name in ["sqlPing", "sqlOpen", "sqlExec", "sqlQuery", "sqlClose"] {
        command(name, move |a| run(name, a));
    }
}

fn b64dec(s: &str) -> Vec<u8> {
    let val = |c: u8| -> Option<u32> {
        match c { b'A'..=b'Z' => Some((c - b'A') as u32), b'a'..=b'z' => Some((c - b'a') as u32 + 26), b'0'..=b'9' => Some((c - b'0') as u32 + 52), b'+' => Some(62), b'/' => Some(63), _ => None }
    };
    let (mut out, mut acc, mut n) = (Vec::new(), 0u32, 0);
    for c in s.bytes() {
        if let Some(v) = val(c) {
            acc = (acc << 6) | v;
            n += 1;
            if n == 4 { out.extend([(acc >> 16) as u8, (acc >> 8) as u8, acc as u8]); acc = 0; n = 0; }
        }
    }
    if n == 2 { out.push((acc >> 4) as u8); } else if n == 3 { out.extend([(acc >> 10) as u8, (acc >> 2) as u8]); }
    out
}

fn b64enc(d: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for ch in d.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if ch.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if ch.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

fn to_sql(v: &Value) -> SqlVal {
    match v {
        Value::Null => SqlVal::Null,
        Value::Bool(b) => SqlVal::Integer(*b as i64),
        Value::Number(n) => n.as_i64().map(SqlVal::Integer).unwrap_or_else(|| SqlVal::Real(n.as_f64().unwrap_or(0.0))),
        Value::String(s) => SqlVal::Text(s.clone()),
        Value::Object(o) => o.get("$blob").and_then(|b| b.as_str()).map(|b| SqlVal::Blob(b64dec(b))).unwrap_or(SqlVal::Null),
        _ => SqlVal::Text(v.to_string()),
    }
}

fn run(cmd: &str, a: &Value) -> Result<Value, String> {
    let mut g = DBS.lock().map_err(|_| "sql: bloqueo envenenado".to_string())?;
    let d = g.as_mut().ok_or("sql no inicializado")?;
    let id = a["db"].as_i64().unwrap_or(-1);
    let params = || -> Vec<SqlVal> { a["params"].as_array().map(|p| p.iter().map(to_sql).collect()).unwrap_or_default() };
    match cmd {
        "sqlPing" => Ok(json!(true)),
        "sqlOpen" => {
            let name: String = a["name"].as_str().unwrap_or("db").chars().filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect();
            let _ = std::fs::create_dir_all(&d.dir);
            let c = Connection::open(d.dir.join(format!("{name}.db"))).map_err(|e| e.to_string())?;
            let n = d.next;
            d.next += 1;
            d.open.insert(n, c);
            Ok(json!({ "db": n }))
        }
        "sqlClose" => {
            d.open.remove(&id);
            Ok(json!(true))
        }
        "sqlExec" => {
            let c = d.open.get(&id).ok_or("base de datos no abierta")?;
            let n = c.execute(a["sql"].as_str().unwrap_or(""), rusqlite::params_from_iter(params())).map_err(|e| e.to_string())?;
            Ok(json!({ "changes": n, "lastId": c.last_insert_rowid() }))
        }
        "sqlQuery" => {
            let c = d.open.get(&id).ok_or("base de datos no abierta")?;
            (|| -> Result<Value, rusqlite::Error> {
                let mut st = c.prepare(a["sql"].as_str().unwrap_or(""))?;
                let cols: Vec<String> = st.column_names().iter().map(|s| s.to_string()).collect();
                let mut rows = st.query(rusqlite::params_from_iter(params()))?;
                let mut out = Vec::new();
                while let Some(r) = rows.next()? {
                    let mut o = serde_json::Map::new();
                    for (i, n) in cols.iter().enumerate() {
                        o.insert(n.clone(), match r.get_ref(i)? {
                            ValueRef::Null => Value::Null,
                            ValueRef::Integer(x) => json!(x),
                            ValueRef::Real(x) => json!(x),
                            ValueRef::Text(t) => json!(String::from_utf8_lossy(t)),
                            ValueRef::Blob(b) => json!({ "$blob": b64enc(b) }),
                        });
                    }
                    out.push(Value::Object(o));
                }
                Ok(Value::Array(out))
            })()
            .map_err(|e| e.to_string())
        }
        other => Err(format!("comando sql desconocido: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ida_y_vuelta() {
        let d = std::env::temp_dir().join("spkui_sqltest");
        let _ = std::fs::remove_dir_all(&d);
        init(Some(d));
        let r = |c: &str, a: Value| crate::api::run_command(c, &a).unwrap().unwrap();
        let db = r("sqlOpen", json!({"name":"t"}))["db"].clone();
        r("sqlExec", json!({"db":db,"sql":"CREATE TABLE kv(k TEXT PRIMARY KEY, v TEXT)"}));
        r("sqlExec", json!({"db":db,"sql":"INSERT INTO kv VALUES(?,?)","params":["a","1"]}));
        assert_eq!(r("sqlQuery", json!({"db":db,"sql":"SELECT k,v FROM kv"})), json!([{"k":"a","v":"1"}]));
    }
}
