import { formatPrice } from '../../../models/format';

export function Price({
  cents,
  size = 'md',
  className = '',
}: {
  cents: number;
  size?: 'sm' | 'md' | 'lg' | 'xl';
  className?: string;
}) {
  const sizes = { sm: 'text-sm', md: 'text-lg', lg: 'text-2xl', xl: 'text-4xl' };
  return (
    <span className={`font-extrabold tabular-nums ${sizes[size]} ${className}`}>
      {formatPrice(cents)}
    </span>
  );
}
