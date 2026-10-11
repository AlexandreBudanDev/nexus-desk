import { describe, expect, it } from 'vitest';
import { findSlot, isValidLayout, planMove, planResize, type Layout, type Limits } from './layout';

const limits: Limits = {
  a: { minW: 1, minH: 2, maxW: 3, maxH: 7 },
  b: { minW: 1, minH: 3, maxW: 2, maxH: 7 },
  c: { minW: 2, minH: 3, maxW: 5, maxH: 7 },
};

// a and b stacked in the left column, c wide in the middle, the rest free
const layout: Layout = {
  a: { x: 0, y: 0, w: 1, h: 3 },
  b: { x: 0, y: 3, w: 1, h: 4 },
  c: { x: 1, y: 0, w: 3, h: 3 },
};

describe('planMove', () => {
  it('moves a widget to a free place and leaves the others alone', () => {
    const plan = planMove('a', { x: 4, y: 0, w: 1, h: 3 }, { x: 4, y: 1 }, layout, limits);
    expect(plan).toMatchObject({ kind: 'move', rect: { x: 4, y: 0, w: 1, h: 3 } });
    expect(plan.kind === 'move' && plan.layout.b).toEqual(layout.b);
  });

  it('accepts a destination that overlaps the widget own previous place', () => {
    const plan = planMove('c', { x: 2, y: 0, w: 3, h: 3 }, { x: 3, y: 1 }, layout, limits);
    expect(plan.kind).toBe('move');
  });

  it('swaps two widgets when each accepts the size of the other', () => {
    const plan = planMove('a', { x: 0, y: 3, w: 1, h: 3 }, { x: 0, y: 4 }, layout, limits);
    expect(plan).toMatchObject({ kind: 'swap', targetId: 'b' });
    expect(plan.kind === 'swap' && plan.layout).toMatchObject({ a: layout.b, b: layout.a });
  });

  it('refuses a swap that would break a size limit', () => {
    // b cannot be 3 wide (maxW 2), so it cannot take the place of c
    const plan = planMove('b', { x: 1, y: 0, w: 1, h: 4 }, { x: 2, y: 1 }, layout, limits);
    expect(plan.kind).toBe('invalid');
  });

  it('refuses a destination outside the grid', () => {
    expect(planMove('a', { x: 5, y: 0, w: 1, h: 3 }, { x: 4, y: 0 }, layout, limits).kind).toBe('invalid');
    expect(planMove('a', { x: 4, y: 5, w: 1, h: 3 }, { x: 4, y: 6 }, layout, limits).kind).toBe('invalid');
  });
});

describe('planResize', () => {
  it('grows into free space', () => {
    expect(planResize('c', { x: 1, y: 0, w: 4, h: 5 }, layout, limits).kind).toBe('resize');
  });

  it('stops at the size limits', () => {
    expect(planResize('a', { x: 0, y: 0, w: 1, h: 1 }, layout, limits).kind).toBe('invalid');
    expect(planResize('b', { x: 0, y: 3, w: 3, h: 4 }, { b: layout.b }, limits).kind).toBe('invalid');
  });

  it('cannot cover another widget or leave the grid', () => {
    expect(planResize('a', { x: 0, y: 0, w: 2, h: 3 }, layout, limits).kind).toBe('invalid');
    expect(planResize('b', { x: 0, y: 3, w: 1, h: 5 }, layout, limits).kind).toBe('invalid');
  });
});

describe('findSlot', () => {
  it('gives back the previous place when it is still free', () => {
    const previous = { x: 4, y: 0, w: 1, h: 3 };
    expect(findSlot(previous, limits.a, layout)).toEqual(previous);
  });

  it('looks for another place of the same size, then of the minimum size', () => {
    expect(findSlot(layout.a, limits.a, layout)).toEqual({ x: 4, y: 0, w: 1, h: 3 });

    const crowded: Layout = { ...layout, d: { x: 4, y: 0, w: 1, h: 5 }, e: { x: 1, y: 3, w: 3, h: 2 } };
    // No 1x3 hole is left, only the two bottom rows of columns 1 to 4
    expect(findSlot(layout.a, limits.a, crowded)).toEqual({ x: 1, y: 5, w: 1, h: 2 });
  });

  it('returns null when the grid is full', () => {
    const full: Layout = { z: { x: 0, y: 0, w: 5, h: 7 } };
    expect(findSlot(layout.a, limits.a, full)).toBeNull();
  });
});

describe('isValidLayout', () => {
  it('accepts a coherent layout', () => {
    expect(isValidLayout(layout, limits)).toBe(true);
  });

  it('rejects overlaps, unknown widgets, broken limits and non-integer cells', () => {
    expect(isValidLayout({ ...layout, a: { x: 0, y: 2, w: 1, h: 3 } }, limits)).toBe(false);
    expect(isValidLayout({ ...layout, ghost: { x: 4, y: 0, w: 1, h: 1 } }, limits)).toBe(false);
    expect(isValidLayout({ a: { x: 0, y: 0, w: 4, h: 3 } }, limits)).toBe(false);
    expect(isValidLayout({ a: { x: 0.5, y: 0, w: 1, h: 3 } }, limits)).toBe(false);
    expect(isValidLayout({ a: { x: 4, y: 5, w: 1, h: 3 } }, limits)).toBe(false);
  });
});
