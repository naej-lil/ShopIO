const dots: Record<string, string> = {
  mercadona: 'bg-store-mercadona',
  carrefour: 'bg-store-carrefour',
  dia: 'bg-store-dia',
};

/** Punto de color de la cadena + nombre (nunca solo el color). */
export function StoreTag({ id, name }: { id: string; name: string }) {
  return (
    <span className="inline-flex items-center gap-2 font-bold">
      <span aria-hidden className={`size-3 rounded-full ${dots[id] ?? 'bg-neutral'}`} />
      {name}
    </span>
  );
}
