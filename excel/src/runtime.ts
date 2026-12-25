// Shared code of the Excel functions: ranges, results and errors.
import { ConstantsError } from '../../wasm/js/index.js';

export type Cell = number | string | boolean;
export type Matrix = Cell[][];

/** One Excel function: the name, the argument names of the library, and the library function. */
export interface Entry {
  id: string;
  args: string[];
  /** scalar: one value. row: value and uncertainty. column: a list of numbers. */
  kind: 'scalar' | 'row' | 'column';
  /** True when the first argument is `c` and may be a range. */
  range: boolean;
  call: (...args: unknown[]) => unknown;
}

export type ErrorCodeText = '#VALUE!' | '#NUM!' | '#N/A';

/** The error that tests see when the Office runtime is not there. */
export class ExcelError extends Error {
  readonly code: ErrorCodeText;
  constructor(code: ErrorCodeText, message: string) {
    super(message);
    this.name = 'ExcelError';
    this.code = code;
  }
}

interface OfficeRuntime {
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidValue: string; invalidNumber: string; notAvailable: string };
}

const NUMBER_ARGUMENTS = new Set(['year', 'from_year', 'to_year']);

/** The Excel error for a library error: `#NUM!` for a number out of range, else `#VALUE!`. */
export function toExcelError(e: unknown, firstInput: unknown): Error {
  let code: ErrorCodeText = '#VALUE!';
  let message = e instanceof Error ? e.message : String(e);
  if (e instanceof ConstantsError) {
    message = `${e.argument}: ${e.reason}`;
    const first = Array.isArray(firstInput) ? (firstInput[0] as unknown[] | undefined)?.[0] : firstInput;
    if (NUMBER_ARGUMENTS.has(e.argument) || (e.argument === 'c' && typeof first === 'number')) code = '#NUM!';
  } else if (e instanceof ExcelError) {
    return e;
  }
  return make(code, message);
}

function make(code: ErrorCodeText, message: string): Error {
  const runtime = (globalThis as { CustomFunctions?: OfficeRuntime }).CustomFunctions;
  if (runtime === undefined) return new ExcelError(code, message);
  const names = { '#VALUE!': runtime.ErrorCode.invalidValue, '#NUM!': runtime.ErrorCode.invalidNumber,
    '#N/A': runtime.ErrorCode.notAvailable };
  return new runtime.Error(names[code], message);
}

function cells(entry: Entry, result: unknown): Cell[] {
  if (entry.kind === 'row') {
    const m = result as { value: number; uncertainty: number };
    return [m.value, m.uncertainty];
  }
  return [result as Cell];
}

function compute(entry: Entry, args: unknown[]): unknown {
  const rest = args.slice(1);
  if (entry.range) {
    const first = args[0];
    const grid: unknown[][] = Array.isArray(first) ? (first as unknown[][]) : [[first]];
    const out: Matrix = [];
    let line: Cell[] = [];
    for (const row of grid) {
      line = [];
      for (const cell of row) {
        const made = cells(entry, entry.call(cell, ...rest));
        if (entry.kind === 'row') out.push(made);
        else line.push(...made);
      }
      if (entry.kind !== 'row') out.push(line);
    }
    return out;
  }
  const result = entry.call(...args);
  if (entry.kind === 'scalar') return result;
  if (entry.kind === 'row') return [cells(entry, result)];
  const list = result as number[];
  if (list.length === 0) throw make('#N/A', 'text: no constant matches the text');
  return list.map((n) => [n]);
}

/** Runs an Excel function. A library error becomes `#VALUE!` or `#NUM!` with the argument name. */
export function invoke(entry: Entry, args: unknown[]): unknown {
  try {
    return compute(entry, args);
  } catch (e) {
    throw toExcelError(e, args[0]);
  }
}
