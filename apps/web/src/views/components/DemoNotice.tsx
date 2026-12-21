import { useCatalog } from '../../controllers/useCatalog';
import { Notice } from './ui/Notice';

/** Spec catalogo/productos-y-precios CA4. */
export default function DemoNotice() {
  const catalog = useCatalog();
  if (!catalog?.demo) return null;
  return (
    <Notice tone="warning" icon="triangle-alert">
      Precios de ejemplo: todavía no mostramos los precios reales de los supermercados. Sirven para
      que pruebes cómo funciona ShopIO.
    </Notice>
  );
}
