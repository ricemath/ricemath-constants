<?php

declare(strict_types=1);

// Loader for use without Composer: require this file once, then use RiceMath\Constants\Codata.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Constants\\';
    if (str_starts_with($class, $prefix)) {
        $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});
