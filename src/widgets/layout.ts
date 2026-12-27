// Pure geometry of the widget grid: no Vue, no DOM, so it can be unit tested.
// Coordinates are cells of the widget area (below the header): x 0..4, y 0..6.

export const GRID_COLS = 5;
export const GRID_ROWS = 7;

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface SizeLimits {
  minW: number;
  minH: number;
  maxW: number;
  maxH: number;
}

export type Layout = Record<string, Rect>;
export type Limits = Record<string, SizeLimits>;

export type Plan =
  // The widget goes to `rect`; `layout` is the result to apply
  | { kind: 'move' | 'resize'; rect: Rect; layout: Layout }
  // The widget takes the place of `targetId`, which takes its place
  | { kind: 'swap'; rect: Rect; targetId: string; layout: Layout }
  // Nothing can be done with the pointer where it is; `rect` is what was attempted
  | { kind: 'invalid'; rect: Rect };

export const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), max);

export const overlaps = (a: Rect, b: Rect) =>
  a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;

export const contains = (rect: Rect, cell: { x: number; y: number }) =>
  cell.x >= rect.x && cell.x < rect.x + rect.w && cell.y >= rect.y && cell.y < rect.y + rect.h;

export const inBounds = (rect: Rect) =>
  rect.x >= 0 && rect.y >= 0 && rect.w >= 1 && rect.h >= 1 && rect.x + rect.w <= GRID_COLS && rect.y + rect.h <= GRID_ROWS;

export const fitsLimits = (rect: Rect, limits: SizeLimits) =>
  rect.w >= limits.minW && rect.w <= limits.maxW && rect.h >= limits.minH && rect.h <= limits.maxH;

/** True when `rect` touches no widget of `layout`, apart from `ignoreId`. */
export const isFree = (rect: Rect, layout: Layout, ignoreId?: string) =>
  inBounds(rect) && Object.entries(layout).every(([id, other]) => id === ignoreId || !overlaps(rect, other));

/**
 * Dragging `id` so that it would sit at `candidate`, with the pointer over `pointerCell`.
 * A free destination moves the widget; a destination occupied by another widget swaps the
 * two, provided each one accepts the size of the other's place.
 */
export const planMove = (
  id: string,
  candidate: Rect,
  pointerCell: { x: number; y: number },
  layout: Layout,
  limits: Limits,
): Plan => {
  const origin = layout[id];
  if (isFree(candidate, layout, id)) {
    return { kind: 'move', rect: candidate, layout: { ...layout, [id]: candidate } };
  }

  const target = Object.entries(layout).find(([otherId, rect]) => otherId !== id && contains(rect, pointerCell));
  if (target) {
    const [targetId, targetRect] = target;
    if (fitsLimits(targetRect, limits[id]) && fitsLimits(origin, limits[targetId])) {
      return {
        kind: 'swap',
        rect: targetRect,
        targetId,
        layout: { ...layout, [id]: targetRect, [targetId]: origin },
      };
    }
  }
  return { kind: 'invalid', rect: candidate };
};

/** Resizing `id` from its bottom-right corner to `candidate` (same origin, new size). */
export const planResize = (id: string, candidate: Rect, layout: Layout, limits: Limits): Plan =>
  fitsLimits(candidate, limits[id]) && isFree(candidate, layout, id)
    ? { kind: 'resize', rect: candidate, layout: { ...layout, [id]: candidate } }
    : { kind: 'invalid', rect: candidate };

/**
 * A place for a widget that is being shown again: its previous rect if it is still free,
 * otherwise the first free spot, trying its previous size and then its minimum size.
 */
export const findSlot = (preferred: Rect, limits: SizeLimits, layout: Layout): Rect | null => {
  if (isFree(preferred, layout)) return preferred;
  const sizes = [
    { w: preferred.w, h: preferred.h },
    { w: limits.minW, h: limits.minH },
  ];
  for (const { w, h } of sizes) {
    for (let y = 0; y + h <= GRID_ROWS; y++) {
      for (let x = 0; x + w <= GRID_COLS; x++) {
        const rect = { x, y, w, h };
        if (isFree(rect, layout)) return rect;
      }
    }
  }
  return null;
};

/** Keeps a saved layout only if every widget is known, in bounds, within limits and apart. */
export const isValidLayout = (layout: Layout, limits: Limits): boolean => {
  const entries = Object.entries(layout);
  return entries.every(
    ([id, rect]) =>
      limits[id] !== undefined &&
      [rect.x, rect.y, rect.w, rect.h].every(Number.isInteger) &&
      inBounds(rect) &&
      fitsLimits(rect, limits[id]) &&
      isFree(rect, layout, id),
  );
};
