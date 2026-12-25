// Entry point of the add-in: connects each id of functions.json to its code.
import { registry } from './registry.ts';
import { invoke } from './runtime.ts';

declare const CustomFunctions: { associate(id: string, fn: (...args: unknown[]) => unknown): void } | undefined;

for (const entry of registry) {
  if (typeof CustomFunctions !== 'undefined') {
    CustomFunctions.associate(entry.id, (...args: unknown[]) => invoke(entry, args));
  }
}
