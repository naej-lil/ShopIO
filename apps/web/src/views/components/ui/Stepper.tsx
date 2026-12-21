import { Icon } from './Icon';

interface StepperProps {
  label: string;
  value: number;
  min: number;
  max: number;
  onChange: (value: number) => void;
  suffix?: (value: number) => string;
}

export function Stepper({ label, value, min, max, onChange, suffix }: StepperProps) {
  const button =
    'inline-flex size-12 items-center justify-center rounded-2xl bg-primary-soft text-primary hover:bg-primary hover:text-on-primary disabled:opacity-40 disabled:hover:bg-primary-soft disabled:hover:text-primary';
  return (
    <div role="group" aria-label={label} className="flex flex-col gap-2">
      <span className="font-bold">{label}</span>
      <div className="flex items-center gap-3">
        <button
          type="button"
          className={button}
          aria-label={`Menos ${label.toLowerCase()}`}
          disabled={value <= min}
          onClick={() => onChange(Math.max(min, value - 1))}
        >
          <Icon name="minus" size={22} />
        </button>
        <output
          aria-live="polite"
          className="min-w-20 text-center text-2xl font-extrabold tabular-nums"
        >
          {value}
          {suffix && (
            <span className="text-fg-muted block text-sm font-semibold">{suffix(value)}</span>
          )}
        </output>
        <button
          type="button"
          className={button}
          aria-label={`Más ${label.toLowerCase()}`}
          disabled={value >= max}
          onClick={() => onChange(Math.min(max, value + 1))}
        >
          <Icon name="plus" size={22} />
        </button>
      </div>
    </div>
  );
}
