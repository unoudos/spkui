<?php
require __DIR__ . '/../src/Ui.php';
use Spkui\Ui;

$n = 0;
Ui::window('Contador', 360, 260);
Ui::h1('Contador');
Ui::bind('n', 'Valor: {}');
Ui::row(function () {
    Ui::button('mas', '+1');
    Ui::button('reset', 'Reset', ['variant' => 'outlined']);
});
Ui::state('n', 0);

Ui::on('mas',   function () use (&$n) { Ui::set('n', ++$n); });
Ui::on('reset', function () use (&$n) { Ui::set('n', $n = 0); });

Ui::run();
