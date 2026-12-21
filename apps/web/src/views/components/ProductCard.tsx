import type { ProductComparisonView, StoreView } from '../../models/catalog';
import { formatPrice, unitPriceLabel } from '../../models/format';
import { Badge } from './ui/Badge';
import { Card } from './ui/Card';
import { IconBubble } from './ui/Icon';
import { Price } from './ui/Price';
import { StoreTag } from './ui/StoreTag';

/** DESIGN.md §6 · ProductCard. */
export function ProductCard({
  product,
  stores,
}: {
  product: ProductComparisonView;
  stores: StoreView[];
}) {
  const storeName = (id: string) => stores.find((s) => s.id === id)?.name ?? id;
  return (
    <Card as="article" className="flex flex-col gap-4">
      <header className="flex items-center gap-3">
        <IconBubble name={product.icon} />
        <h3 className="text-lg font-bold">{product.name}</h3>
      </header>
      <ul className="flex flex-col gap-2">
        {product.offers.map((offer) => (
          <li
            key={offer.store_id}
            className={`flex items-center justify-between gap-3 rounded-2xl p-3 ${
              offer.is_cheapest ? 'bg-accent-soft ring-accent ring-2' : 'bg-surface-muted'
            }`}
          >
            <div className="flex min-w-0 flex-col gap-1">
              <StoreTag id={offer.store_id} name={storeName(offer.store_id)} />
              <span className="text-fg-muted truncate text-sm">{offer.item_name}</span>
              {offer.is_cheapest && (
                <span>
                  <Badge tone="accent" icon="trophy">
                    Más barato
                  </Badge>
                </span>
              )}
            </div>
            <div className="flex shrink-0 flex-col items-end">
              <Price cents={offer.price_cents} />
              <span className="text-fg-muted text-sm tabular-nums">
                {formatPrice(offer.unit_price_cents)}
                {unitPriceLabel(product.unit)}
              </span>
            </div>
          </li>
        ))}
      </ul>
    </Card>
  );
}
