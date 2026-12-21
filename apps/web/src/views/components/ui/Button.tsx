import type { ButtonHTMLAttributes, ReactNode } from 'react';
import { Icon } from './Icon';

type Variant = 'primary' | 'secondary' | 'ghost';

const variants: Record<Variant, string> = {
  primary: 'bg-primary text-on-primary hover:bg-primary-hover shadow-card',
  secondary: 'border-2 border-primary text-primary bg-surface hover:bg-primary-soft',
  ghost: 'text-primary hover:bg-primary-soft',
};

export const buttonClasses = (variant: Variant = 'primary', full = false) =>
  `inline-flex min-h-12 items-center justify-center gap-2 rounded-2xl px-5 font-bold transition-colors duration-150 motion-reduce:transition-none disabled:cursor-not-allowed disabled:opacity-60 ${variants[variant]} ${full ? 'w-full' : ''}`;

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  icon?: string;
  full?: boolean;
  children: ReactNode;
}

export function Button({
  variant = 'primary',
  icon,
  full,
  className = '',
  children,
  ...props
}: ButtonProps) {
  return (
    <button type="button" className={`${buttonClasses(variant, full)} ${className}`} {...props}>
      {icon && <Icon name={icon} size={20} />}
      {children}
    </button>
  );
}
