<?php
// ISS Tracker: la página pide la posición cada 2 s (spkui_emit('pedir')); PHP la descarga y la devuelve con Spkui::eval.
// PHP no tiene hilos: para no congelar la ventana, la descarga se hace en un proceso PHP aparte (--fetch)
// que se lanza en el callback y cuyo resultado se recoge en la petición siguiente.
// Necesita extension=openssl (https) en php.ini; si existe la extensión curl se usa esa.

const ISS_API = 'https://api.wheretheiss.at/v1/satellites/25544';

function descargar(string $url, ?string &$error): ?string
{
    if (function_exists('curl_init')) {
        $c = curl_init($url);
        curl_setopt_array($c, [CURLOPT_RETURNTRANSFER => true, CURLOPT_TIMEOUT => 5, CURLOPT_FOLLOWLOCATION => true]);
        $r = curl_exec($c);
        if ($r === false) $error = 'curl: ' . curl_error($c);
        curl_close($c);
        return $r === false ? null : $r;
    }
    $r = @file_get_contents($url, false, stream_context_create(['http' => ['timeout' => 5]]));
    if ($r === false) $error = (error_get_last()['message'] ?? 'file_get_contents falló') . ' (¿extension=openssl activada en php.ini?)';
    return $r === false ? null : $r;
}

// Modo hijo: bucle que descarga cada 2 s y escribe el JSON en un archivo; termina si el padre deja de dar señales.
if (($argv[1] ?? '') === '--loop') {
    $out = $argv[2]; $hb = $out . '.hb';
    while (is_file($hb) && time() - filemtime($hb) < 10) {
        clearstatcache();
        $err = null; $r = descargar(ISS_API, $err);
        file_put_contents($out, $r !== null ? $r : 'ERR:' . $err);
        sleep(2);
    }
    @unlink($out); @unlink($hb);
    exit(0);
}
require __DIR__ . '/../src/Spkui.php';
use Spkui\Spkui;

function lanzar(string $out)
{
    touch($out . '.hb');
    $nul = PHP_OS_FAMILY === 'Windows' ? 'NUL' : '/dev/null';
    return @proc_open([PHP_BINARY, __FILE__, '--loop', $out],
        [['file', $nul, 'r'], ['file', $nul, 'w'], ['file', $nul, 'w']], $pipes);
}

function enviar(string $json): void
{
    $d = json_decode($json, true);
    if (!$d || !isset($d['latitude'])) {
        $msg = str_starts_with($json, 'ERR:') ? substr($json, 4) : 'respuesta inesperada: ' . substr($json, 0, 80);
        if (stripos($msg, 'certificate') !== false) $msg .= ' → PHP no tiene certificados raíz: descarga https://curl.se/ca/cacert.pem y pon curl.cainfo y openssl.cafile en php.ini';
        fwrite(STDERR, "[ISS] $msg\n");
        Spkui::eval('window.onIssError(' . json_encode($msg, JSON_UNESCAPED_UNICODE) . ')');
        return;
    }
    $datos = ['lat' => $d['latitude'], 'lon' => $d['longitude'], 'alt' => $d['altitude'],
              'vel' => $d['velocity'], 'visibility' => $d['visibility']];
    echo sprintf("[ISS] lat=%.2f lon=%.2f\n", $datos['lat'], $datos['lon']);
    Spkui::eval('window.onIss(' . json_encode($datos) . ')');
}

$html = file_get_contents(__DIR__ . '/../../examples/web/iss.html');
$out  = sys_get_temp_dir() . DIRECTORY_SEPARATOR . 'spkui_iss_' . getmypid() . '.json';
$hijo = null; $ultimo = '';
Spkui::onMessage(function (string $name, string $data) use (&$hijo, &$ultimo, $out) {
    if ($name !== 'pedir') return;
    if (!$hijo) $hijo = lanzar($out);
    touch($out . '.hb');                          // señal de vida para el hijo
    $j = @file_get_contents($out);                // lectura instantánea: no bloquea la ventana
    if ($j !== false && $j !== '' && $j !== $ultimo) { $ultimo = $j; enviar($j); }
});
register_shutdown_function(function () use ($out) { @unlink($out . '.hb'); });   // el hijo se cierra solo
Spkui::run($html, 'ISS Tracker', 900, 620);
