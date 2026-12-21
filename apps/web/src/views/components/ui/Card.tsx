import type { HTMLAttributes, ReactNode } from 'react';

export function Card({
  children,
  className = '',
  as: Tag = 'div',
  ...props
}: HTMLAttributes<HTMLElement> & {
  children: ReactNode;
  as?: 'div' | 'section' | 'article' | 'li';
}) {
  return (
    <Tag className={`rounded-card bg-surface shadow-card p-4 sm:p-6 ${className}`} {...props}>
      {children}
    </Tag>
  );
}
