// Spec plataforma/salud-api — CA3, CA4
import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { HealthBadge } from './HealthBadge';

describe('HealthBadge', () => {
  it('muestra API operativa y la versión (CA3)', () => {
    render(<HealthBadge state={{ kind: 'up', version: '0.1.0' }} />);
    expect(screen.getByRole('status')).toHaveTextContent('API operativa · v0.1.0');
  });

  it('muestra API no disponible (CA4)', () => {
    render(<HealthBadge state={{ kind: 'down' }} />);
    expect(screen.getByRole('status')).toHaveTextContent('API no disponible');
  });

  it('muestra comprobando mientras carga', () => {
    render(<HealthBadge state={{ kind: 'loading' }} />);
    expect(screen.getByRole('status')).toHaveTextContent('Comprobando API…');
  });
});
