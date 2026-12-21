import { useId, type InputHTMLAttributes } from 'react';

interface TextFieldProps extends InputHTMLAttributes<HTMLInputElement> {
  label: string;
  error?: string | null;
  hint?: string;
}

export function TextField({ label, error, hint, id, className = '', ...props }: TextFieldProps) {
  const generated = useId();
  const inputId = id ?? generated;
  const describedBy = error ? `${inputId}-error` : hint ? `${inputId}-hint` : undefined;
  return (
    <div className={`flex flex-col gap-1.5 ${className}`}>
      <label htmlFor={inputId} className="font-bold">
        {label}
      </label>
      <input
        id={inputId}
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy}
        className={`bg-surface focus:border-primary min-h-12 rounded-2xl border-2 px-4 text-base outline-none ${
          error ? 'border-danger' : 'border-border'
        }`}
        {...props}
      />
      {hint && !error && (
        <span id={`${inputId}-hint`} className="text-fg-muted text-sm">
          {hint}
        </span>
      )}
      {error && (
        <span id={`${inputId}-error`} className="text-danger text-sm font-semibold">
          {error}
        </span>
      )}
    </div>
  );
}
