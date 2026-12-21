export function Skeleton({ className = '' }: { className?: string }) {
  return (
    <div
      aria-hidden
      className={`rounded-card bg-surface-muted animate-pulse motion-reduce:animate-none ${className}`}
    />
  );
}

export function SkeletonList({
  count = 3,
  label = 'Cargando…',
}: {
  count?: number;
  label?: string;
}) {
  return (
    <div role="status" aria-label={label} className="flex flex-col gap-4">
      {Array.from({ length: count }, (_, i) => (
        <Skeleton key={i} className="h-28" />
      ))}
    </div>
  );
}
