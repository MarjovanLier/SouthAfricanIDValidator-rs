<?php

/**
 * Answers calls to the PHP library, one JSON line in and one JSON line out, for the Rust parity test.
 *
 * Usage: php tools/oracle.php <path to a SouthAfricanIDValidator checkout with `composer install` run>
 *
 * Each input line is {"class": "<short class>", "method": "<name>", "arguments": [...]}. A string
 * argument is {"hex": "<hex>"}, so invalid UTF-8 survives JSON; a list stands for a PHP list.
 * Each output line is {"result": <value>} with the same encoding: a string as {"hex": ...}, an
 * array as a list of [key, value] pairs (keys as strings), an enum case as its backing value.
 */

declare(strict_types=1);

$arguments = $_SERVER['argv'] ?? [];
$root = is_array($arguments) ? ($arguments[1] ?? null) : null;
if (!is_string($root)) {
    fwrite(STDERR, "Usage: php tools/oracle.php <path to SouthAfricanIDValidator>\n");
    exit(1);
}

require $root . '/vendor/autoload.php';

/**
 * Turns an encoded argument back into its PHP value.
 */
function decode(mixed $value): mixed
{
    if (is_array($value) && array_key_exists('hex', $value) && is_string($value['hex'])) {
        return (string) hex2bin($value['hex']);
    }

    if (is_array($value)) {
        return array_map(decode(...), $value);
    }

    return $value;
}

/**
 * Encodes a PHP result for the Rust side.
 */
function encode(mixed $value): mixed
{
    if (is_string($value)) {
        return ['hex' => bin2hex($value)];
    }

    if ($value instanceof BackedEnum) {
        return $value->value;
    }

    if (is_array($value)) {
        $pairs = [];
        foreach ($value as $key => $item) {
            $pairs[] = [encode((string) $key), encode($item)];
        }

        return $pairs;
    }

    return $value;
}

while (($line = fgets(STDIN)) !== false) {
    $call = json_decode($line, associative: true, flags: JSON_THROW_ON_ERROR);
    $class = is_array($call) ? ($call['class'] ?? null) : null;
    $method = is_array($call) ? ($call['method'] ?? null) : null;
    $values = is_array($call) ? ($call['arguments'] ?? null) : null;
    $fullClass = 'MarjovanLier\\SouthAfricanIDValidator\\' . (is_string($class) ? $class : '');
    if (!is_string($method) || !is_array($values) || !method_exists($fullClass, $method)) {
        fwrite(STDERR, "Not a call: {$line}");
        exit(1);
    }

    $result = new ReflectionMethod($fullClass, $method)->invoke(null, ...array_map(decode(...), $values));
    if ($result instanceof MarjovanLier\SouthAfricanIDValidator\DTO\IDValidationResult) {
        $result = $result->toArray();
    }

    echo json_encode(['result' => encode($result)], JSON_THROW_ON_ERROR), "\n";
}
