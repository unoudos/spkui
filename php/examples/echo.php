<?php
// Canal página <-> PHP: la página emite con spkui_emit y PHP contesta con Spkui::eval.
require __DIR__ . '/../src/Spkui.php';
use Spkui\Spkui;

$html = file_get_contents(__DIR__ . '/../../examples/web/echo.html');
Spkui::onMessage(function (string $name, string $data) {
    $p = json_decode($data, true) ?: [];
    echo "[PHP] $name: $data\n";
    $resp = $name === 'texto' ? 'Eco: ' . strtoupper((string)($p['valor'] ?? '')) : "Recibí $name";
    Spkui::eval('window.onHost(' . json_encode(['respuesta' => $resp], JSON_UNESCAPED_UNICODE) . ')');
});
echo 'cerrada, código ', Spkui::run($html, 'Canal página <-> PHP', 500, 400), "\n";
