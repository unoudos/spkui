<?php
//require __DIR__ . '/../vendor/autoload.php';
require __DIR__ . '/../src/Vspk.php';
use Vspk\Vspk;

$n = 0;
$html = <<<'HTML'
<!doctype html><meta charset=utf-8>
<body style="font:24px sans-serif;text-align:center;margin-top:60px">
<h1 id=n>0</h1>
<button onclick="vspk_emit('mas', {})">+1</button>
<button onclick="vspk_emit('reset', {})">Reset</button>
</body>
HTML;

echo Vspk::version(), "\n";
Vspk::onMessage(function (string $name, string $data) use (&$n) {
    $n = $name === 'mas' ? $n + 1 : 0;
    Vspk::eval("document.getElementById('n').textContent = $n");
});
echo 'cerrada, código ', Vspk::run($html, 'Contador (vspk como DLL)', 360, 260), "\n";
