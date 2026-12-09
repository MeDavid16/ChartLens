/** Drags smaller than this (CSS px) count as a click, not a capture. */
export const MIN_DRAG = 8;

export function normaliseDrag(x0: number, y0: number, x1: number, y1: number) {
  return { x: Math.min(x0, x1), y: Math.min(y0, y1), w: Math.abs(x1 - x0), h: Math.abs(y1 - y0) };
}
