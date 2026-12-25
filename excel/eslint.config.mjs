// Flat config. It needs eslint and typescript-eslint (the gate stops when eslint is missing).
import tseslint from 'typescript-eslint';

export default tseslint.config(
  { ignores: ['node_modules/**'] },
  ...tseslint.configs.strict,
  {
    files: ['**/*.ts'],
    rules: { '@typescript-eslint/no-explicit-any': 'error', eqeqeq: 'error' },
  },
);
