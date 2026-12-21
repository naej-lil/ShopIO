import type { Diet } from './generated/Diet';
import type { Meal } from './generated/Meal';
import type { Unit } from './generated/Unit';

const euros = new Intl.NumberFormat('es-ES', { style: 'currency', currency: 'EUR' });

/** 125 → "1,25 €" */
export function formatPrice(cents: number): string {
  return euros.format(cents / 100);
}

const decimal = (value: number, digits = 2) =>
  new Intl.NumberFormat('es-ES', { maximumFractionDigits: digits }).format(value);

/** Cantidad legible: 0.25 kg → "250 g", 1.5 l → "1,5 L", 3 ud → "3". */
export function formatQuantity(quantity: number, unit: Unit): string {
  if (unit === 'kg')
    return quantity < 1 ? `${decimal(quantity * 1000, 0)} g` : `${decimal(quantity)} kg`;
  if (unit === 'l')
    return quantity < 1 ? `${decimal(quantity * 1000, 0)} ml` : `${decimal(quantity)} L`;
  return decimal(quantity, 1);
}

export function unitPriceLabel(unit: Unit): string {
  return { kg: '/kg', l: '/L', ud: '/ud' }[unit];
}

export const MEALS: { id: Meal; label: string }[] = [
  { id: 'desayuno', label: 'Desayuno' },
  { id: 'comida', label: 'Comida' },
  { id: 'merienda', label: 'Merienda' },
  { id: 'cena', label: 'Cena' },
];

export const DIETS: { id: Diet; label: string }[] = [
  { id: 'vegetariana', label: 'Vegetariana' },
  { id: 'vegana', label: 'Vegana' },
  { id: 'sin_gluten', label: 'Sin gluten' },
];

/** Los 14 alérgenos de declaración obligatoria en la UE (Reglamento 1169/2011). */
export const ALLERGENS: { id: string; label: string }[] = [
  { id: 'gluten', label: 'Gluten' },
  { id: 'crustaceos', label: 'Crustáceos' },
  { id: 'huevo', label: 'Huevo' },
  { id: 'pescado', label: 'Pescado' },
  { id: 'cacahuete', label: 'Cacahuete' },
  { id: 'soja', label: 'Soja' },
  { id: 'leche', label: 'Leche' },
  { id: 'frutos-cascara', label: 'Frutos de cáscara' },
  { id: 'apio', label: 'Apio' },
  { id: 'mostaza', label: 'Mostaza' },
  { id: 'sesamo', label: 'Sésamo' },
  { id: 'sulfitos', label: 'Sulfitos' },
  { id: 'altramuces', label: 'Altramuces' },
  { id: 'moluscos', label: 'Moluscos' },
];

export const mealLabel = (meal: Meal) => MEALS.find((m) => m.id === meal)?.label ?? meal;
export const dietLabel = (diet: Diet) => DIETS.find((d) => d.id === diet)?.label ?? diet;
export const allergenLabel = (id: string) => ALLERGENS.find((a) => a.id === id)?.label ?? id;
