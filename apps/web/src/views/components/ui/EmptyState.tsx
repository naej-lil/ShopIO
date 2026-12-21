import type { ReactNode } from 'react';
import { IconBubble } from './Icon';

export function EmptyState({
  icon,
  title,
  children,
}: {
  icon: string;
  title: string;
  children?: ReactNode;
}) {
  return (
    <div className="rounded-card bg-surface shadow-card flex flex-col items-center gap-3 p-8 text-center">
      <IconBubble name={icon} size="lg" />
      <p className="text-lg font-bold">{title}</p>
      {children && <div className="text-fg-muted">{children}</div>}
    </div>
  );
}
