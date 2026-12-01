<?php
//require __DIR__ . '/../vendor/autoload.php';
require __DIR__ . '/../src/Spkui.php';
use Spkui\Spkui;

$n = 0;
$html = <<<'HTML'
<!doctype html><meta charset=utf-8>
<body style="font:24px sans-serif;text-align:center;margin-top:60px">
<h1 id=n>0</h1>
<button onclick="spkui_emit('mas', {})">+1</button>
<button onclick="spkui_emit('reset', {})">Reset</button>
</body>
HTML;

echo Spkui::version(), "\n";
Spkui::onMessage(function (string $name, string $data) use (&$n) {
    $n = $name === 'mas' ? $n + 1 : 0;
    Spkui::eval("document.getElementById('n').textContent = $n");
});
echo 'cerrada, código ', Spkui::run($html, 'Contador (spkui como DLL)', 360, 260), "\n";
