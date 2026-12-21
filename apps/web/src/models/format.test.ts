import { describe, expect, it } from 'vitest';
import { formatPrice, formatQuantity } from './format';

const nbsp = (s: string) => s.replace(/\u00a0/g, ' ');

describe('formatPrice', () => {
  it('formatea céntimos en euros con formato español', () => {
    expect(nbsp(formatPrice(125))).toBe('1,25 €');
    expect(nbsp(formatPrice(6000))).toBe('60,00 €');
  });
});

describe('formatQuantity', () => {
  it('usa gramos y mililitros por debajo de la unidad', () => {
    expect(formatQuantity(0.25, 'kg')).toBe('250 g');
    expect(formatQuantity(1.5, 'kg')).toBe('1,5 kg');
    expect(formatQuantity(0.2, 'l')).toBe('200 ml');
    expect(formatQuantity(3, 'ud')).toBe('3');
  });
});
