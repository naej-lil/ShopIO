// Spec recetas/recetario — CA5
import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import type { RecipeDetailView } from '../../models/recipes';
import { RecipeView } from './RecipeDetail';

const recipe: RecipeDetailView = {
  id: 'tortilla-de-patatas',
  name: 'Tortilla de patatas',
  icon: 'egg-fried',
  description: 'La de toda la vida.',
  servings: 4,
  minutes: 40,
  difficulty: 'media',
  meals: ['comida', 'cena'],
  diets: ['vegetariana', 'sin_gluten'],
  allergens: ['huevo'],
  people: 2,
  ingredients: [
    {
      product_id: 'huevos',
      name: 'Huevos',
      icon: 'egg',
      quantity: 3,
      unit: 'ud',
      note: null,
      pantry: false,
    },
    {
      product_id: 'sal',
      name: 'Sal',
      icon: 'package',
      quantity: 0.005,
      unit: 'kg',
      note: null,
      pantry: true,
    },
  ],
  steps: ['Bate los huevos.'],
  estimated_cost_cents: 210,
  source: 'ShopIO',
  author: 'ShopIO',
  license: 'CC BY 4.0',
  source_url: null,
};

describe('RecipeView', () => {
  it('muestra la atribución y la licencia (CA5)', () => {
    render(<RecipeView recipe={recipe} people={2} onPeople={() => undefined} />);
    expect(screen.getByText(/Receta de ShopIO · Licencia CC BY 4.0/)).toBeInTheDocument();
  });

  it('muestra alérgenos, coste y básicos de despensa', () => {
    render(<RecipeView recipe={recipe} people={2} onPeople={() => undefined} />);
    expect(screen.getByText('Huevo')).toBeInTheDocument();
    expect(screen.getByText(/2,10/)).toBeInTheDocument();
    expect(screen.getByText('En casa')).toBeInTheDocument();
  });
});
