// Internal rounding shared by the generated single-precision forms.
import { ConstantsError } from './index.js';

export function single(value) {
  const rounded = Math.fround(value);
  if (Number.isFinite(value) && !Number.isFinite(rounded)) {
    throw new ConstantsError('invalid_input', 'result', 'the result is outside the range of f32');
  }
  return rounded;
}
