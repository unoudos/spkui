# Licencias de terceros

spkui es software libre bajo licencia **MIT** (ver `LICENSE`), © 2026 Victor (@uno_u_dos). Funciona gracias al trabajo de muchas otras personas.
Esta lista reconoce a quienes hicieron posible spkui. Cada proyecto conserva su propia licencia y su copyright.

> Generado a partir de `Cargo.lock`. Cubre las dependencias que se compilan en **Windows** (267 crates). Falta repetirlo con la compilación de Linux y macOS (más crates de GTK/WebKitGTK, D-Bus, Cocoa…), y revisar las licencias que indican «ver archivo».

## 1. Componentes principales

| Proyecto | Para qué se usa en spkui | Licencia |
|---|---|---|
| [wry](https://github.com/tauri-apps/wry) | WebView nativo (WebView2 en Windows, WebKitGTK en Linux, WKWebView en macOS) | Apache-2.0 o MIT |
| [tao](https://github.com/tauri-apps/tao) | Ventanas y bucle de eventos | Apache-2.0 |
| [muda](https://github.com/tauri-apps/muda) | Menús nativos | Apache-2.0 o MIT |
| [SQLite](https://www.sqlite.org) (vía rusqlite) | Base de datos incluida | Dominio público (envoltorio MIT) |
| [reqwest](https://github.com/seanmonstar/reqwest) | `fetch` sin CORS | MIT o Apache-2.0 |
| [serialport](https://github.com/serialport/serialport-rs) | Puerto serie | **MPL-2.0** (copyleft débil por archivo: se usa sin modificar) |
| [btleplug](https://github.com/deviceplug/btleplug) | Bluetooth LE | MIT / Apache-2.0 / BSD-3-Clause |
| [portable-pty](https://github.com/wez/wezterm) | Terminal (PTY) | MIT |
| [rfd](https://github.com/PolyMeilex/rfd) | Diálogos de archivo | MIT |
| [tokio](https://github.com/tokio-rs/tokio) | Runtime asíncrono | MIT |
| [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) | Motor web en Windows (runtime de Microsoft, no se incluye; se usa el instalado en el sistema) | Términos de Microsoft |

En Linux, spkui usa GTK 3 y WebKitGTK del sistema (LGPL), enlazados dinámicamente: no se incluyen en spkui.

## 2. Librerías JavaScript que distribuye Spork (no forman parte de `spkui.dll`)

| Proyecto | Versión | Licencia | Notas |
|---|---|---|---|
| [Three.js](https://threejs.org) | r170 | MIT | © 2010-2024 Three.js Authors |
| [PixiJS](https://pixijs.com) | 8.22 | MIT | |
| [Chart.js](https://www.chartjs.org) | 4.6.1 / 4.4.7 | MIT | © Chart.js Contributors; incluye @kurkle/color (© Jukka Kurkela, MIT) |
| [q5.js](https://q5js.org) | — | ver proyecto | No se incluye: se carga desde un CDN al ejecutar |
| [Cheerio](https://cheerio.js.org) | 1.0.0 | MIT | No se incluye: se carga desde un CDN al ejecutar |

## 3. Crates de Rust compilados en Windows

| Crate | Versión | Licencia | Autoría | Enlace |
|---|---|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | Jonas Schievink, oyvindln | https://github.com/oyvindln/adler2 |
| ahash | 0.8.12 | MIT OR Apache-2.0 | Tom Kaitchuck | https://github.com/tkaitchuck/ahash |
| anyhow | 1.0.104 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/anyhow |
| arboard | 3.6.1 | MIT OR Apache-2.0 |  | https://github.com/1Password/arboard |
| async-lock | 3.4.2 | Apache-2.0 OR MIT | Stjepan Glavina | https://github.com/smol-rs/async-lock |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/async-trait |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | Stjepan Glavina, Contributors to futures-rs | https://github.com/smol-rs/atomic-waker |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | Josh Stone | https://github.com/cuviper/autocfg |
| base64 | 0.22.1 | MIT OR Apache-2.0 | Marshall Pierce | https://github.com/marshallpierce/rust-base64 |
| bitflags | 1.3.2 | MIT/Apache-2.0 | The Rust Project Developers | https://github.com/bitflags/bitflags |
| bitflags | 2.13.1 | MIT OR Apache-2.0 | The Rust Project Developers | https://github.com/bitflags/bitflags |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | RustCrypto Developers | https://github.com/RustCrypto/utils |
| btleplug | 0.11.8 | MIT/Apache-2.0/BSD-3-Clause | Nonpolynomial, LLC | https://github.com/deviceplug/btleplug |
| bumpalo | 3.20.3 | MIT OR Apache-2.0 | Nick Fitzgerald | https://github.com/fitzgen/bumpalo |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | Lokathor | https://github.com/Lokathor/bytemuck |
| byteorder-lite | 0.1.0 | Unlicense OR MIT |  | https://github.com/image-rs/byteorder-lite |
| bytes | 1.12.1 | MIT | Carl Lerche, Sean McArthur | https://github.com/tokio-rs/bytes |
| cc | 1.4.4 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/cc-rs |
| cfg-if | 1.0.4 | MIT OR Apache-2.0 | Alex Crichton | https://github.com/rust-lang/cfg-if |
| clipboard-win | 5.4.1 | BSL-1.0 | Douman | https://github.com/DoumanAsh/clipboard-win |
| cookie | 0.18.2 | MIT OR Apache-2.0 | Sergio Benitez, Alex Crichton | https://github.com/SergioBenitez/cookie-rs |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | RustCrypto Developers | https://github.com/RustCrypto/utils |
| crc32fast | 1.5.1 | MIT OR Apache-2.0 | Sam Rijs, Alex Crichton | https://github.com/srijs/rust-crc32fast |
| crossbeam-channel | 0.5.16 | MIT OR Apache-2.0 |  | https://github.com/crossbeam-rs/crossbeam |
| crossbeam-utils | 0.8.22 | MIT OR Apache-2.0 |  | https://github.com/crossbeam-rs/crossbeam |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | RustCrypto Developers | https://github.com/RustCrypto/traits |
| dashmap | 6.2.1 | MIT | Acrimon | https://github.com/xacrimon/dashmap |
| deranged | 0.5.8 | MIT OR Apache-2.0 | Jacob Pratt | https://github.com/jhpratt/deranged |
| digest | 0.10.7 | MIT OR Apache-2.0 | RustCrypto Developers | https://github.com/RustCrypto/traits |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | Jane Lusby | https://github.com/yaahc/displaydoc |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | Ashish Myles, Runji Wang | https://github.com/marcianx/downcast-rs |
| dpi | 0.1.2 | Apache-2.0 AND MIT |  | https://github.com/rust-windowing/winit |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | Kornel | https://gitlab.com/kornelski/dunce |
| encoding_rs | 0.8.35 | (Apache-2.0 OR MIT) AND BSD-3-Clause | Henri Sivonen | https://github.com/hsivonen/encoding_rs |
| equivalent | 1.0.2 | Apache-2.0 OR MIT |  | https://github.com/indexmap-rs/equivalent |
| error-code | 3.4.0 | BSL-1.0 | Douman | https://github.com/DoumanAsh/error-code |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | Stjepan Glavina, John Nunley | https://github.com/smol-rs/event-listener |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | John Nunley | https://github.com/smol-rs/event-listener-strategy |
| fallible-iterator | 0.3.0 | MIT/Apache-2.0 | Steven Fackler | https://github.com/sfackler/rust-fallible-iterator |
| fallible-streaming-iterator | 0.1.9 | MIT/Apache-2.0 | Steven Fackler | https://github.com/sfackler/fallible-streaming-iterator |
| fax | 0.2.7 | MIT | Sebastian K | https://github.com/pdf-rs/fax |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | The image-rs Developers | https://github.com/image-rs/fdeflate |
| filedescriptor | 0.8.3 | MIT | Wez Furlong | https://github.com/wezterm/wezterm |
| filetime | 0.2.29 | MIT/Apache-2.0 | Alex Crichton | https://github.com/alexcrichton/filetime |
| find-msvc-tools | 0.1.11 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/cc-rs |
| flate2 | 1.1.10 | MIT OR Apache-2.0 | Alex Crichton, Josh Triplett | https://github.com/rust-lang/flate2-rs |
| fnv | 1.0.7 | Apache-2.0 / MIT | Alex Crichton | https://github.com/servo/rust-fnv |
| form_urlencoded | 1.2.2 | MIT OR Apache-2.0 | The rust-url developers | https://github.com/servo/rust-url |
| futures | 0.3.34 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/futures-rs |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/futures-rs |
| futures-core | 0.3.34 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/futures-rs |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/futures-rs |
| futures-io | 0.3.34 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/futures-rs |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/futures-rs |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/futures-rs |
| futures-task | 0.3.34 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/futures-rs |
| futures-util | 0.3.34 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/futures-rs |
| generic-array | 0.14.7 | MIT | Bartłomiej Kamiński, Aaron Trent | https://github.com/fizyk20/generic-array.git |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | The Rand Project Developers | https://github.com/rust-random/getrandom |
| getrandom | 0.4.3 | MIT OR Apache-2.0 | The Rand Project Developers | https://github.com/rust-random/getrandom |
| h2 | 0.4.19 | MIT | Carl Lerche, Sean McArthur | https://github.com/hyperium/h2 |
| half | 2.7.1 | MIT OR Apache-2.0 | Kathryn Long | https://github.com/VoidStarKat/half-rs |
| hashbrown | 0.14.5 | MIT OR Apache-2.0 | Amanieu d'Antras | https://github.com/rust-lang/hashbrown |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/hashbrown |
| hashlink | 0.9.1 | MIT OR Apache-2.0 | kyren | https://github.com/kyren/hashlink |
| heck | 0.4.1 | MIT OR Apache-2.0 | Without Boats | https://github.com/withoutboats/heck |
| http | 1.5.0 | MIT OR Apache-2.0 | Alex Crichton, Carl Lerche, Sean McArthur | https://github.com/hyperium/http |
| http-body | 1.1.0 | MIT | Carl Lerche, Lucio Franco, Sean McArthur | https://github.com/hyperium/http-body |
| http-body-util | 0.1.5 | MIT | Carl Lerche, Lucio Franco, Sean McArthur | https://github.com/hyperium/http-body |
| httparse | 1.10.1 | MIT OR Apache-2.0 | Sean McArthur | https://github.com/seanmonstar/httparse |
| hyper | 1.11.1 | MIT | Sean McArthur | https://github.com/hyperium/hyper |
| hyper-rustls | 0.27.9 | Apache-2.0 OR ISC OR MIT |  | https://github.com/rustls/hyper-rustls |
| hyper-tls | 0.6.0 | MIT/Apache-2.0 | Sean McArthur | https://github.com/hyperium/hyper-tls |
| hyper-util | 0.1.20 | MIT | Sean McArthur | https://github.com/hyperium/hyper-util |
| icu_collections | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| icu_locale_core | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| icu_normalizer | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| icu_normalizer_data | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| icu_properties | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| icu_properties_data | 2.3.0 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| icu_provider | 2.3.1 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| idna | 1.1.0 | MIT OR Apache-2.0 | The rust-url developers | https://github.com/servo/rust-url/ |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | The rust-url developers | https://github.com/hsivonen/idna_adapter |
| image | 0.25.10 | MIT OR Apache-2.0 | The image-rs Developers | https://github.com/image-rs/image |
| indexmap | 2.14.1 | Apache-2.0 OR MIT |  | https://github.com/indexmap-rs/indexmap |
| instant | 0.1.13 | BSD-3-Clause | sebcrozet | https://github.com/sebcrozet/instant |
| ipnet | 2.12.1 | MIT OR Apache-2.0 | Kris Price | https://github.com/krisprice/ipnet |
| itoa | 1.0.18 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/itoa |
| keyboard-types | 0.7.0 | MIT OR Apache-2.0 | Pyfisch | https://github.com/pyfisch/keyboard-types |
| lazy_static | 1.5.0 | MIT OR Apache-2.0 | Marvin Löbel | https://github.com/rust-lang-nursery/lazy-static.rs |
| libc | 0.2.189 | MIT OR Apache-2.0 |  | https://github.com/rust-lang/libc |
| libsqlite3-sys | 0.30.1 | MIT | The rusqlite developers | https://github.com/rusqlite/rusqlite |
| litemap | 0.8.3 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | Amanieu d'Antras | https://github.com/Amanieu/parking_lot |
| log | 0.4.34 | MIT OR Apache-2.0 | The Rust Project Developers | https://github.com/rust-lang/log |
| memchr | 2.8.3 | Unlicense OR MIT | Andrew Gallant, bluss | https://github.com/BurntSushi/memchr |
| memoffset | 0.6.5 | MIT | Gilad Naaman | https://github.com/Gilnaa/memoffset |
| memoffset | 0.9.1 | MIT | Gilad Naaman | https://github.com/Gilnaa/memoffset |
| mime | 0.3.17 | MIT OR Apache-2.0 | Sean McArthur | https://github.com/hyperium/mime |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | Frommi, oyvindln, Rich Geldreich richgel99@gmail.com | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | Frommi, oyvindln, Rich Geldreich richgel99@gmail.com | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide |
| mio | 1.2.3 | MIT | Carl Lerche, Thomas de Zeeuw, Tokio Contributors | https://github.com/tokio-rs/mio |
| moxcms | 0.8.1 | BSD-3-Clause OR Apache-2.0 | Radzivon Bartoshyk | https://github.com/awxkee/moxcms.git |
| muda | 0.15.3 | Apache-2.0 OR MIT |  | https://github.com/amrbashir/muda |
| native-tls | 0.2.18 | MIT OR Apache-2.0 | Steven Fackler | https://github.com/rust-native-tls/rust-native-tls |
| nix | 0.25.1 | MIT | The nix-rust Project Developers | https://github.com/nix-rust/nix |
| notify | 6.1.1 | CC0-1.0 | Félix Saparelli, Daniel Faust, Aron Heinecke | https://github.com/notify-rs/notify.git |
| notify-rust | 4.18.0 | MIT OR Apache-2.0 | Hendrik Sollich | https://github.com/hoodie/notify-rust |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | Jacob Pratt | https://github.com/jhpratt/num-conv |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | The Rust Project Developers | https://github.com/rust-num/num-traits |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | Aleksey Kladov | https://github.com/matklad/once_cell |
| parking | 2.2.1 | Apache-2.0 OR MIT | Stjepan Glavina, The Rust Project Developers | https://github.com/smol-rs/parking |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | Amanieu d'Antras | https://github.com/Amanieu/parking_lot |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | Amanieu d'Antras | https://github.com/Amanieu/parking_lot |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | The rust-url developers | https://github.com/servo/rust-url/ |
| pin-project-lite | 0.2.17 | Apache-2.0 OR MIT |  | https://github.com/taiki-e/pin-project-lite |
| pin-utils | 0.1.0 | MIT OR Apache-2.0 | Josef Brandl | https://github.com/rust-lang-nursery/pin-utils |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | Alex Crichton | https://github.com/rust-lang/pkg-config-rs |
| png | 0.18.1 | MIT OR Apache-2.0 | The image-rs Developers | https://github.com/image-rs/image-png |
| portable-pty | 0.8.1 | MIT | Wez Furlong | https://github.com/wez/wezterm |
| potential_utf | 0.1.6 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| powerfmt | 0.2.0 | MIT OR Apache-2.0 | Jacob Pratt | https://github.com/jhpratt/powerfmt |
| proc-macro-crate | 1.3.1 | MIT OR Apache-2.0 | Bastian Köcher | https://github.com/bkchr/proc-macro-crate |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | David Tolnay, Alex Crichton | https://github.com/dtolnay/proc-macro2 |
| pxfm | 0.1.30 | BSD-3-Clause OR Apache-2.0 | Radzivon Bartoshyk | https://github.com/awxkee/pxfm |
| quick-error | 2.0.1 | MIT/Apache-2.0 | Paul Colomiets, Colin Kiegel | http://github.com/tailhook/quick-error |
| quote | 1.0.47 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/quote |
| raw-window-handle | 0.5.2 | MIT OR Apache-2.0 OR Zlib | Osspial | https://github.com/rust-windowing/raw-window-handle |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | Osspial | https://github.com/rust-windowing/raw-window-handle |
| reqwest | 0.12.28 | MIT OR Apache-2.0 | Sean McArthur | https://github.com/seanmonstar/reqwest |
| rfd | 0.12.1 | MIT | Poly | https://github.com/PolyMeilex/rfd |
| ring | 0.17.14 | Apache-2.0 AND ISC |  | https://github.com/briansmith/ring |
| rusqlite | 0.32.1 | MIT | The rusqlite developers | https://github.com/rusqlite/rusqlite |
| rustls | 0.23.43 | Apache-2.0 OR ISC OR MIT |  | https://github.com/rustls/rustls |
| rustls-pki-types | 1.15.1 | MIT OR Apache-2.0 |  | https://github.com/rustls/pki-types |
| rustls-webpki | 0.103.15 | ISC |  | https://github.com/rustls/webpki |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/rustversion |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | David Tolnay | https://github.com/dtolnay/ryu |
| same-file | 1.0.6 | Unlicense/MIT | Andrew Gallant | https://github.com/BurntSushi/same-file |
| schannel | 0.1.29 | MIT | Steven Fackler, Steffen Butzer | https://github.com/steffengy/schannel-rs |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | bluss | https://github.com/bluss/scopeguard |
| semver | 1.0.28 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/semver |
| serde | 1.0.229 | MIT OR Apache-2.0 | Erick Tryzelaar, David Tolnay | https://github.com/serde-rs/serde |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | Erick Tryzelaar, David Tolnay | https://github.com/serde-rs/serde |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | Erick Tryzelaar, David Tolnay | https://github.com/serde-rs/serde |
| serde_json | 1.0.151 | MIT OR Apache-2.0 | Erick Tryzelaar, David Tolnay | https://github.com/serde-rs/json |
| serde_spanned | 0.6.9 | MIT OR Apache-2.0 |  | https://github.com/toml-rs/toml |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | Anthony Ramine | https://github.com/nox/serde_urlencoded |
| serial | 0.4.0 | MIT | David Cuddeback | https://github.com/dcuddeback/serial-rs |
| serial-core | 0.4.0 | MIT | David Cuddeback | https://github.com/dcuddeback/serial-rs |
| serial-windows | 0.4.0 | MIT | David Cuddeback | https://github.com/dcuddeback/serial-rs |
| serialport | 4.10.1 | MPL-2.0 | Bryant Mairs, Jesse Braham | https://github.com/serialport/serialport-rs |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | RustCrypto Developers | https://github.com/RustCrypto/hashes |
| shared_library | 0.1.9 | Apache-2.0/MIT | Pierre Krieger | https://github.com/tomaka/shared_library/ |
| shell-words | 1.1.1 | MIT/Apache-2.0 | Tomasz Miąsko | https://github.com/tmiasko/shell-words |
| shlex | 2.0.1 | MIT OR Apache-2.0 | comex, Fenhl, Adrian Taylor y otros | https://github.com/comex/rust-shlex |
| simd-adler32 | 0.3.10 | MIT | Marvin Countryman | https://github.com/mcountryman/simd-adler32 |
| siphasher | 1.0.3 | MIT/Apache-2.0 | Frank Denis | https://github.com/jedisct1/rust-siphash |
| slab | 0.4.12 | MIT | Carl Lerche | https://github.com/tokio-rs/slab |
| smallvec | 1.15.2 | MIT OR Apache-2.0 | The Servo Project Developers | https://github.com/servo/rust-smallvec |
| socket2 | 0.6.5 | MIT OR Apache-2.0 | Alex Crichton, Thomas de Zeeuw | https://github.com/rust-lang/socket2 |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | Robert Grosse | https://github.com/storyyeller/stable_deref_trait |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | Nikolai Vazquez | https://github.com/nvzqz/static-assertions-rs |
| subtle | 2.6.1 | BSD-3-Clause | Isis Lovecruft, Henry de Valence | https://github.com/dalek-cryptography/subtle |
| syn | 2.0.119 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/syn |
| syn | 3.0.4 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/syn |
| sync_wrapper | 1.0.2 | Apache-2.0 | Actyx AG | https://github.com/Actyx/sync_wrapper |
| synstructure | 0.13.2 | MIT | Nika Layzell | https://github.com/mystor/synstructure |
| tao | 0.30.8 | Apache-2.0 | Tauri Programme within The Commons Conservancy, The winit contributors | https://github.com/tauri-apps/tao |
| target-lexicon | 0.12.16 | Apache-2.0 WITH LLVM-exception | Dan Gohman | https://github.com/bytecodealliance/target-lexicon |
| tauri-winrt-notification | 0.7.3 | MIT OR Apache-2.0 | allenbenz, Tauri Programme within The Commons Conservancy | https://github.com/tauri-apps/winrt-notification |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/thiserror |
| thiserror | 2.0.20 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/thiserror |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/thiserror |
| thiserror-impl | 2.0.20 | MIT OR Apache-2.0 | David Tolnay | https://github.com/dtolnay/thiserror |
| tiff | 0.11.3 | MIT | The image-rs Developers | https://github.com/image-rs/image-tiff |
| time | 0.3.55 | MIT OR Apache-2.0 | Jacob Pratt, Time contributors | https://github.com/time-rs/time |
| time-core | 0.1.9 | MIT OR Apache-2.0 | Jacob Pratt, Time contributors | https://github.com/time-rs/time |
| time-macros | 0.2.32 | MIT OR Apache-2.0 | Jacob Pratt, Time contributors | https://github.com/time-rs/time |
| tinystr | 0.8.4 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| tokio | 1.53.1 | MIT | Tokio Contributors | https://github.com/tokio-rs/tokio |
| tokio-native-tls | 0.3.1 | MIT | Tokio Contributors | https://github.com/tokio-rs/tls |
| tokio-rustls | 0.26.5 | MIT OR Apache-2.0 |  | https://github.com/rustls/tokio-rustls |
| tokio-stream | 0.1.19 | MIT | Tokio Contributors | https://github.com/tokio-rs/tokio |
| tokio-util | 0.7.19 | MIT | Tokio Contributors | https://github.com/tokio-rs/tokio |
| toml | 0.5.11 | MIT/Apache-2.0 | Alex Crichton | https://github.com/toml-rs/toml |
| toml_edit | 0.19.15 | MIT OR Apache-2.0 | Andronik Ordian, Ed Page | https://github.com/toml-rs/toml |
| tower | 0.5.3 | MIT | Tower Maintainers | https://github.com/tower-rs/tower |
| tower-http | 0.6.11 | MIT | Tower Maintainers | https://github.com/tower-rs/tower-http |
| tower-layer | 0.3.3 | MIT | Tower Maintainers | https://github.com/tower-rs/tower |
| tower-service | 0.3.3 | MIT | Tower Maintainers | https://github.com/tower-rs/tower |
| tracing | 0.1.44 | MIT | Eliza Weisman, Tokio Contributors | https://github.com/tokio-rs/tracing |
| tracing-attributes | 0.1.31 | MIT | Tokio Contributors, Eliza Weisman, David Barsky | https://github.com/tokio-rs/tracing |
| tracing-core | 0.1.36 | MIT | Tokio Contributors | https://github.com/tokio-rs/tracing |
| try-lock | 0.2.5 | MIT | Sean McArthur | https://github.com/seanmonstar/try-lock |
| typenum | 1.20.1 | MIT OR Apache-2.0 |  | https://github.com/paholg/typenum |
| unicode-ident | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | David Tolnay | https://github.com/dtolnay/unicode-ident |
| unicode-segmentation | 1.13.3 | MIT OR Apache-2.0 | kwantam, Manish Goregaokar | https://github.com/unicode-rs/unicode-segmentation |
| untrusted | 0.9.0 | ISC | Brian Smith | https://github.com/briansmith/untrusted |
| url | 2.5.8 | MIT OR Apache-2.0 | The rust-url developers | https://github.com/servo/rust-url |
| utf8_iter | 1.0.4 | Apache-2.0 OR MIT | Henri Sivonen | https://github.com/hsivonen/utf8_iter |
| uuid | 1.26.0 | Apache-2.0 OR MIT | Ashley Mannix, Dylan DPC, Hunar Roop Kahlon | https://github.com/uuid-rs/uuid |
| vcpkg | 0.2.15 | MIT/Apache-2.0 | Jim McGrath | https://github.com/mcgoo/vcpkg-rs |
| version_check | 0.9.5 | MIT/Apache-2.0 | Sergio Benitez | https://github.com/SergioBenitez/version_check |
| walkdir | 2.5.0 | Unlicense/MIT | Andrew Gallant | https://github.com/BurntSushi/walkdir |
| want | 0.3.1 | MIT | Sean McArthur | https://github.com/seanmonstar/want |
| webview2-com | 0.39.1 | MIT |  | https://github.com/wravery/webview2-rs |
| webview2-com-macros | 0.8.1 | MIT |  | https://github.com/wravery/webview2-rs |
| webview2-com-sys | 0.39.1 | MIT |  | https://github.com/wravery/webview2-rs |
| weezl | 0.1.12 | MIT OR Apache-2.0 | The image-rs Developers | https://github.com/image-rs/weezl |
| winapi | 0.3.9 | MIT/Apache-2.0 | Peter Atashian | https://github.com/retep998/winapi-rs |
| winapi-util | 0.1.11 | Unlicense OR MIT | Andrew Gallant | https://github.com/BurntSushi/winapi-util |
| windows | 0.58.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows | 0.61.3 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows | 0.62.2 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-collections | 0.2.0 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-core | 0.58.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-core | 0.61.2 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-core | 0.62.2 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-future | 0.2.1 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-future | 0.3.2 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-implement | 0.58.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-interface | 0.58.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-link | 0.1.3 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-numerics | 0.2.0 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-registry | 0.6.1 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-result | 0.2.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-result | 0.3.4 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-result | 0.4.1 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-strings | 0.1.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-strings | 0.4.2 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-sys | 0.48.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-sys | 0.59.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-targets | 0.48.5 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-threading | 0.1.0 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows-version | 0.1.7 | MIT OR Apache-2.0 |  | https://github.com/microsoft/windows-rs |
| windows_x86_64_msvc | 0.48.5 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | Microsoft | https://github.com/microsoft/windows-rs |
| winnow | 0.5.40 | MIT |  | https://github.com/winnow-rs/winnow |
| winreg | 0.10.1 | MIT | Igor Shaula | https://github.com/gentoo90/winreg-rs |
| winres | 0.1.12 | MIT | Max Resch | https://github.com/mxre/winres |
| writeable | 0.6.4 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| wry | 0.57.0 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy | https://github.com/tauri-apps/wry |
| yoke | 0.8.3 | Unicode-3.0 | Manish Goregaokar | https://github.com/unicode-org/icu4x |
| yoke-derive | 0.8.2 | Unicode-3.0 | Manish Goregaokar | https://github.com/unicode-org/icu4x |
| zerocopy | 0.8.56 | BSD-2-Clause OR Apache-2.0 OR MIT |  | https://github.com/google/zerocopy |
| zerocopy-derive | 0.8.56 | BSD-2-Clause OR Apache-2.0 OR MIT |  | https://github.com/google/zerocopy |
| zerofrom | 0.1.8 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| zerofrom-derive | 0.1.7 | Unicode-3.0 | Manish Goregaokar | https://github.com/unicode-org/icu4x |
| zeroize | 1.9.0 | Apache-2.0 OR MIT | The RustCrypto Project Developers | https://github.com/RustCrypto/utils |
| zerotrie | 0.2.5 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| zerovec | 0.11.8 | Unicode-3.0 | The ICU4X Project Developers | https://github.com/unicode-org/icu4x |
| zerovec-derive | 0.11.6 | Unicode-3.0 | Manish Goregaokar | https://github.com/unicode-org/icu4x |
| zlib-rs | 0.6.7 | Zlib |  | https://github.com/trifectatechfoundation/zlib-rs |
| zmij | 1.0.23 | MIT | David Tolnay | https://github.com/dtolnay/zmij |
| zune-core | 0.5.3 | MIT OR Apache-2.0 OR Zlib |  | https://github.com/etemesi254/zune-image |
| zune-jpeg | 0.5.15 | MIT OR Apache-2.0 OR Zlib | caleb | https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg |
