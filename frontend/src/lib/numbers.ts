const ONES = ['null', 'üks', 'kaks', 'kolm', 'neli', 'viis', 'kuus', 'seitse', 'kaheksa', 'üheksa'];
const TEENS = [
  'kümme',
  'üksteist',
  'kaksteist',
  'kolmteist',
  'neliteist',
  'viisteist',
  'kuusteist',
  'seitseteist',
  'kaheksateist',
  'üheksateist',
];

export function numberToEstonian(n: number): string {
  if (!Number.isInteger(n) || n < 0 || n > 1000) {
    throw new RangeError(`unsupported number: ${n}`);
  }
  if (n === 1000) return 'tuhat';
  if (n < 10) return ONES[n];
  if (n < 20) return TEENS[n - 10];
  if (n < 100) {
    const tens = `${ONES[Math.floor(n / 10)]}kümmend`;
    const ones = n % 10;
    return ones ? `${tens} ${ONES[ones]}` : tens;
  }
  const hundreds = Math.floor(n / 100);
  const prefix = hundreds === 1 ? 'sada' : `${ONES[hundreds]}sada`;
  const rest = n % 100;
  return rest ? `${prefix} ${numberToEstonian(rest)}` : prefix;
}

// Постоянный набор, чтобы прогресс по числам накапливался между занятиями.
export const NUMBER_POOL: number[] = [
  ...Array.from({ length: 21 }, (_, i) => i),
  30, 40, 50, 60, 70, 80, 90, 100,
  21, 25, 34, 42, 47, 58, 63, 76, 89, 99, 101, 150, 200, 365, 999, 1000,
];
