import {
  Apple,
  ArrowLeft,
  Banana,
  Bean,
  Beef,
  BookOpen,
  CalendarDays,
  Carrot,
  ChefHat,
  Cherry,
  CircleAlert,
  CircleCheck,
  Citrus,
  Clock,
  CookingPot,
  Croissant,
  CupSoda,
  Drumstick,
  Droplet,
  Egg,
  EggFried,
  Fish,
  Flame,
  Ham,
  House,
  Info,
  Leaf,
  ListChecks,
  LogOut,
  MapPin,
  Milk,
  Minus,
  Package,
  PiggyBank,
  Plus,
  RefreshCw,
  Salad,
  Sandwich,
  Save,
  Search,
  SearchX,
  ShoppingBasket,
  ShoppingCart,
  Soup,
  Sparkles,
  Store,
  Tag,
  TriangleAlert,
  Trophy,
  User,
  Users,
  UtensilsCrossed,
  Wallet,
  Wheat,
  X,
  type LucideIcon,
} from 'lucide-react';

/** Iconos disponibles por nombre (DESIGN.md §4). La BD guarda estos nombres. */
const ICONS = {
  apple: Apple,
  'arrow-left': ArrowLeft,
  banana: Banana,
  bean: Bean,
  beef: Beef,
  'book-open': BookOpen,
  'calendar-days': CalendarDays,
  carrot: Carrot,
  'chef-hat': ChefHat,
  cherry: Cherry,
  'circle-alert': CircleAlert,
  'circle-check': CircleCheck,
  citrus: Citrus,
  clock: Clock,
  'cooking-pot': CookingPot,
  croissant: Croissant,
  'cup-soda': CupSoda,
  drumstick: Drumstick,
  droplet: Droplet,
  egg: Egg,
  'egg-fried': EggFried,
  fish: Fish,
  flame: Flame,
  ham: Ham,
  house: House,
  info: Info,
  leaf: Leaf,
  'list-checks': ListChecks,
  'log-out': LogOut,
  'map-pin': MapPin,
  milk: Milk,
  minus: Minus,
  package: Package,
  'piggy-bank': PiggyBank,
  plus: Plus,
  'refresh-cw': RefreshCw,
  salad: Salad,
  sandwich: Sandwich,
  save: Save,
  search: Search,
  'search-x': SearchX,
  'shopping-basket': ShoppingBasket,
  'shopping-cart': ShoppingCart,
  soup: Soup,
  sparkles: Sparkles,
  store: Store,
  tag: Tag,
  'triangle-alert': TriangleAlert,
  trophy: Trophy,
  user: User,
  users: Users,
  'utensils-crossed': UtensilsCrossed,
  wallet: Wallet,
  wheat: Wheat,
  x: X,
} satisfies Record<string, LucideIcon>;

export type IconName = keyof typeof ICONS;

interface IconProps {
  name: IconName | (string & {});
  size?: number;
  className?: string;
  label?: string;
}

export function Icon({ name, size = 20, className, label }: IconProps) {
  const Component: LucideIcon = ICONS[name as IconName] ?? Package;
  return (
    <Component
      size={size}
      strokeWidth={2}
      className={className}
      aria-hidden={label ? undefined : true}
      aria-label={label}
      role={label ? 'img' : undefined}
    />
  );
}

/** Icono dentro de un círculo suave: "avatar" de productos y recetas. */
export function IconBubble({
  name,
  size = 'md',
  tone = 'primary',
}: {
  name: string;
  size?: 'md' | 'lg';
  tone?: 'primary' | 'accent';
}) {
  const box = size === 'lg' ? 'size-16' : 'size-12';
  const colors = tone === 'accent' ? 'bg-accent-soft text-warning' : 'bg-primary-soft text-primary';
  return (
    <span
      className={`inline-flex shrink-0 items-center justify-center rounded-full ${box} ${colors}`}
    >
      <Icon name={name} size={size === 'lg' ? 32 : 24} />
    </span>
  );
}
