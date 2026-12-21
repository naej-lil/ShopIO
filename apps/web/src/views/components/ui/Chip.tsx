import { Icon } from './Icon';

interface ChipProps {
  label: string;
  pressed: boolean;
  onToggle: () => void;
  icon?: string;
}

/** Opción conmutable (DESIGN.md §6). */
export function Chip({ label, pressed, onToggle, icon }: ChipProps) {
  return (
    <button
      type="button"
      aria-pressed={pressed}
      onClick={onToggle}
      className={`inline-flex min-h-11 items-center gap-1.5 rounded-full border-2 px-4 text-sm font-bold transition-colors duration-150 motion-reduce:transition-none ${
        pressed
          ? 'border-primary bg-primary-soft text-primary'
          : 'border-border bg-surface text-fg hover:border-primary'
      }`}
    >
      {pressed ? <Icon name="circle-check" size={18} /> : icon && <Icon name={icon} size={18} />}
      {label}
    </button>
  );
}
