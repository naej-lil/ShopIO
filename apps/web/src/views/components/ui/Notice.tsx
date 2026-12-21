import type { ReactNode } from 'react';
import { Icon } from './Icon';

export function Notice({
  tone = 'neutral',
  icon = 'info',
  children,
}: {
  tone?: 'neutral' | 'warning' | 'danger' | 'success';
  icon?: string;
  children: ReactNode;
}) {
  const tones = {
    neutral: 'bg-neutral-soft text-fg',
    warning: 'bg-warning-soft text-warning',
    danger: 'bg-danger-soft text-danger',
    success: 'bg-success-soft text-success',
  };
  return (
    <div
      role={tone === 'danger' ? 'alert' : 'note'}
      className={`flex items-start gap-3 rounded-2xl p-4 ${tones[tone]}`}
    >
      <Icon name={icon} size={22} className="mt-0.5 shrink-0" />
      <div className="font-semibold">{children}</div>
    </div>
  );
}
