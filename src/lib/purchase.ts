import type { PurchasePreferences, PurchaseProduct } from "./types";

export const DEFAULT_PURCHASE: PurchasePreferences = {
  enabled: false, checkoutMode: "account", priority: [],
};

export function orderedProducts(products: PurchaseProduct[], priority: string[]): PurchaseProduct[] {
  const ranks = new Map(priority.map((key, index) => [key, index]));
  return [...products].sort((a, b) => (ranks.get(a.key) ?? Infinity) - (ranks.get(b.key) ?? Infinity));
}

export function moveProduct(products: PurchaseProduct[], from: string, to: string): PurchaseProduct[] {
  const start = products.findIndex((p) => p.key === from);
  const end = products.findIndex((p) => p.key === to);
  if (start < 0 || end < 0 || start === end) return products;
  const next = [...products];
  const [item] = next.splice(start, 1);
  if (!item) return products;
  next.splice(end, 0, item);
  return next;
}
