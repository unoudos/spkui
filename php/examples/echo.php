<?php
// Canal página <-> PHP: la página emite con vspk_emit y PHP contesta con Vspk::eval.
require __DIR__ . '/../src/Vspk.php';
use Vspk\Vspk;

$html = file_get_contents(__DIR__ . '/../../examples/web/echo.html');
Vspk::onMessage(function (string $name, string $data) {
    $p = json_decode($data, true) ?: [];
    echo "[PHP] $name: $data\n";
    $resp = $name === 'texto' ? 'Eco: ' . strtoupper((string)($p['valor'] ?? '')) : "Recibí $name";
    Vspk::eval('window.onHost(' . json_encode(['respuesta' => $resp], JSON_UNESCAPED_UNICODE) . ')');
});
echo 'cerrada, código ', Vspk::run($html, 'Canal página <-> PHP', 500, 400), "\n";
