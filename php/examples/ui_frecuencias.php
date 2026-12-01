<?php
// Receptor de frecuencias (equivalente a demo_ui.c, ui_frecuencias.py y ui_frecuencias.ts).
require __DIR__ . '/../src/Ui.php';
use Spkui\Ui;

const N = 256;
$freq = 433.9; $gain = 40.0; $barriendo = false;
$promediar = false; $prom = null; $paso = 0;   // el barrido cuenta pasos enteros (430 + paso*0.1): sin deriva de flotantes

/** Un pico en la frecuencia elegida (su altura depende de la ganancia) más ruido; ventana 430–440 MHz. */
function espectro(float $freq, float $gain): void
{
    global $promediar, $prom;   // media móvil exponencial de las últimas pasadas
    $d = [];
    for ($i = 0; $i < N; $i++) {
        $f = 430 + 10 * $i / (N - 1);
        $pico = exp(-pow(($f - $freq) / 0.15, 2));
        $d[] = -90 + $gain * 0.5 * $pico + mt_rand() / mt_getrandmax() * 4;
    }
    if ($promediar) {   // con «Promediar» el ruido baja y el pico se estabiliza
        $prom = $prom === null ? $d : array_map(fn($a, $b) => 0.8 * $a + 0.2 * $b, $prom, $d);
        $d = $prom;
    } else {
        $prom = null;
    }
    Ui::plotData('espectro', $d);
}

Ui::window('Receptor', 520, 680);
Ui::card(function () use ($freq, $gain) {
    Ui::h3('Sintonía');
    Ui::bind('freq', 'Frecuencia: {} MHz', 1);
    Ui::slider('freq', 430, 440, $freq, ['step' => 0.1]);
    Ui::bind('gain', 'Ganancia: {} dB', 0);
    Ui::slider('gain', 0, 100, $gain, ['step' => 1]);
    Ui::progress('gain', 0, 100);
});
Ui::row(function () {
    Ui::select('modo', ['fm' => 'FM', 'am' => 'AM', 'usb' => 'USB']);
    Ui::checkbox('avg', 'Promediar');
});
Ui::row(function () { Ui::bind('estado', 'Estado: {}'); });
Ui::state('estado', 'listo');
Ui::plot('espectro', 200, -100, -30, N);
Ui::row(function () {
    Ui::button('barrido', 'Barrido');
    Ui::button('reset', 'Reset', ['variant' => 'outlined']);
});

Ui::on('ui:ready', function () use (&$freq, &$gain) { espectro($freq, $gain); });
Ui::on('freq',     function ($v) use (&$freq, &$gain) { $freq = $v; espectro($freq, $gain); });
Ui::on('gain',     function ($v) use (&$freq, &$gain) { $gain = $v; espectro($freq, $gain); });
// pulsa Barrido: empieza a barrer 430→440; otra vez: para. Ui::every = temporizador en la página (llega 'tick' cada 40 ms)
Ui::on('barrido',  function () use (&$freq, &$barriendo, &$paso) {
    $barriendo = !$barriendo;
    if ($barriendo) { $paso = 0; $freq = 430.0; Ui::every('tick', 40); } else { Ui::cancel('tick'); }
    Ui::set('estado', $barriendo ? 'barriendo…' : 'barrido parado');
});
Ui::on('tick',     function () use (&$freq, &$gain, &$barriendo, &$paso) {
    $paso++;
    $freq = round(430 + $paso * 0.1, 1);
    if ($paso >= 100) { $freq = 440.0; $barriendo = false; Ui::cancel('tick'); Ui::set('estado', 'barrido terminado'); }
    Ui::set('freq', $freq);
    espectro($freq, $gain);
});
Ui::on('reset',    function () use (&$freq, &$gain, &$barriendo, &$prom) {
    $barriendo = false; $prom = null; Ui::cancel('tick'); $freq = 433.9; Ui::set('freq', $freq); espectro($freq, $gain);
});
Ui::on('modo',     function ($v) { Ui::set('estado', "modo $v"); });
Ui::on('avg',      function ($v) use (&$promediar, &$prom) { $promediar = (bool)$v; $prom = null; Ui::set('estado', $v ? 'promediado ON' : 'promediado OFF'); });

Ui::run();
