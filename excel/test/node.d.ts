// The small part of the Node API that the tests use (no @types/node needed).
declare module 'node:fs' {
  export function readFileSync(path: string | URL, encoding: 'utf8'): string;
}
declare module 'node:assert/strict' {
  export function equal(actual: unknown, expected: unknown, message?: string): void;
  export function ok(value: unknown, message?: string): asserts value;
}
declare const process: { argv: string[] };
declare const console: { log(...a: unknown[]): void };
