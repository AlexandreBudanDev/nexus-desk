<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue';
import { Move, MoveDiagonal2 } from 'lucide-vue-next';
import { useWidgetStore } from '../../stores/widgets';
import { GRID_COLS, GRID_ROWS, clamp, planMove, planResize, type Plan, type Rect } from '../../widgets/layout';

// The header occupies the first row of the grid, above the widget area
const HEADER_ROWS = 1;

const store = useWidgetStore();
const grid = ref<HTMLElement | null>(null);

interface Gesture {
  id: string;
  mode: 'move' | 'resize';
  startX: number;
  startY: number;
  origin: Rect;
  // Pointer travel in pixels, used to make the dragged card follow the pointer
  dx: number;
  dy: number;
  plan: Plan;
}

const gesture = ref<Gesture | null>(null);

const cellStyle = (rect: Rect) => ({
  gridColumn: `${rect.x + 1} / span ${rect.w}`,
  gridRow: `${rect.y + 1 + HEADER_ROWS} / span ${rect.h}`,
});

// Pixel geometry of the widget area, read when a gesture needs it (the window can be resized)
const measure = () => {
  const element = grid.value!;
  const box = element.getBoundingClientRect();
  const style = getComputedStyle(element);
  const [left, right, top, bottom] = [style.paddingLeft, style.paddingRight, style.paddingTop, style.paddingBottom].map(parseFloat);
  const gapX = parseFloat(style.columnGap) || 0;
  const gapY = parseFloat(style.rowGap) || 0;
  const rows = GRID_ROWS + HEADER_ROWS;
  const cellW = (box.width - left - right - gapX * (GRID_COLS - 1)) / GRID_COLS;
  const cellH = (box.height - top - bottom - gapY * (rows - 1)) / rows;
  return {
    left: box.left + left,
    top: box.top + top + HEADER_ROWS * (cellH + gapY),
    stepX: cellW + gapX,
    stepY: cellH + gapY,
  };
};

const startGesture = (event: PointerEvent, id: string, mode: Gesture['mode']) => {
  if (!store.isEditingLayout || event.button !== 0) return;
  event.preventDefault();
  try {
    // Keeps receiving the pointer when it leaves the card during the gesture
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  } catch {
    // No capture available for this pointer: the gesture still works over the card
  }
  const origin = store.visibleLayout[id];
  gesture.value = {
    id,
    mode,
    startX: event.clientX,
    startY: event.clientY,
    origin,
    dx: 0,
    dy: 0,
    plan: { kind: mode, rect: origin, layout: store.visibleLayout },
  };
};

const updateGesture = (event: PointerEvent) => {
  const current = gesture.value;
  if (!current) return;
  const { left, top, stepX, stepY } = measure();
  const dx = event.clientX - current.startX;
  const dy = event.clientY - current.startY;
  const { origin, id } = current;
  const limits = store.limits[id];

  let plan: Plan;
  if (current.mode === 'move') {
    const candidate = {
      ...origin,
      x: clamp(origin.x + Math.round(dx / stepX), 0, GRID_COLS - origin.w),
      y: clamp(origin.y + Math.round(dy / stepY), 0, GRID_ROWS - origin.h),
    };
    const pointerCell = {
      x: clamp(Math.floor((event.clientX - left) / stepX), 0, GRID_COLS - 1),
      y: clamp(Math.floor((event.clientY - top) / stepY), 0, GRID_ROWS - 1),
    };
    plan = planMove(id, candidate, pointerCell, store.visibleLayout, store.limits);
  } else {
    // The size follows the pointer but never leaves the widget limits or the grid
    const candidate = {
      ...origin,
      w: clamp(origin.w + Math.round(dx / stepX), limits.minW, Math.min(limits.maxW, GRID_COLS - origin.x)),
      h: clamp(origin.h + Math.round(dy / stepY), limits.minH, Math.min(limits.maxH, GRID_ROWS - origin.y)),
    };
    plan = planResize(id, candidate, store.visibleLayout, store.limits);
  }
  gesture.value = { ...current, dx, dy, plan };
};

const endGesture = () => {
  const current = gesture.value;
  gesture.value = null;
  if (current && current.plan.kind !== 'invalid') store.applyLayout(current.plan.layout);
};

const cancelGesture = () => {
  gesture.value = null;
};

const isActive = (id: string) => gesture.value?.id === id;

// The dragged card follows the pointer; the dashed preview shows where it will land
const itemStyle = (id: string) => {
  const rect = store.visibleLayout[id];
  const current = gesture.value;
  if (current?.id === id && current.mode === 'move') {
    return {
      ...cellStyle(rect),
      transform: `translate(${current.dx}px, ${current.dy}px)`,
      zIndex: 30,
      transition: 'none',
    };
  }
  return cellStyle(rect);
};

const preview = computed(() => {
  const current = gesture.value;
  if (!current) return null;
  const { plan } = current;
  const unchanged =
    plan.kind !== 'invalid' && plan.kind !== 'swap' && Object.entries(plan.rect).every(([key, value]) => current.origin[key as keyof Rect] === value);
  if (unchanged) return null;
  return { rect: plan.rect, invalid: plan.kind === 'invalid' };
});

const swapTargetId = computed(() => (gesture.value?.plan.kind === 'swap' ? gesture.value.plan.targetId : null));

const sizeLabel = (id: string) => {
  const rect = isActive(id) && gesture.value!.mode === 'resize' ? gesture.value!.plan.rect : store.visibleLayout[id];
  return `${rect.w} × ${rect.h}`;
};

const handleKeyDown = (event: KeyboardEvent) => {
  if (event.key !== 'Escape' || !store.isEditingLayout) return;
  if (gesture.value) cancelGesture();
  else store.isEditingLayout = false;
};

onMounted(() => window.addEventListener('keydown', handleKeyDown));
onUnmounted(() => window.removeEventListener('keydown', handleKeyDown));
</script>

<template>
  <div ref="grid" class="grid grid-cols-5 grid-rows-8 gap-4 h-full w-full px-4 pb-4 pt-1">
    <!-- Header Bar -->
    <div class="col-span-5 row-span-1 flex items-start justify-center">
      <slot name="header"></slot>
    </div>

    <!-- Where the widget being moved or resized would land -->
    <div
      v-if="preview"
      :class="['rounded-3xl border-2 border-dashed pointer-events-none z-20', preview.invalid ? 'layout-preview-invalid' : 'layout-preview']"
      :style="cellStyle(preview.rect)"
    ></div>

    <!-- Widgets declared in widgets/registry.ts, placed from the saved layout -->
    <div
      v-for="widget in store.enabledWidgets"
      :key="widget.id"
      :class="['relative min-w-0 min-h-0', store.isEditingLayout ? '' : 'transition-transform duration-200']"
      :style="itemStyle(widget.id)"
    >
      <component
        :is="widget.component"
        :class="['h-full transition-opacity', isActive(widget.id) ? 'opacity-80' : '']"
        :inert="store.isEditingLayout"
      />

      <!-- Edit mode: the whole card is a drag handle, the corner resizes -->
      <div
        v-if="store.isEditingLayout"
        :class="[
          'absolute inset-0 z-10 rounded-3xl border-2 flex flex-col items-center justify-center gap-1 select-none touch-none backdrop-blur-[2px] bg-white/30 dark:bg-black/30',
          isActive(widget.id) ? 'cursor-grabbing' : 'cursor-grab',
          swapTargetId === widget.id ? 'layout-swap-target' : 'layout-handle'
        ]"
        @pointerdown="startGesture($event, widget.id, 'move')"
        @pointermove="updateGesture"
        @pointerup="endGesture"
        @pointercancel="cancelGesture"
      >
        <Move class="w-5 h-5 text-slate-700 dark:text-slate-200" />
        <span class="text-sm font-semibold text-slate-800 dark:text-slate-100 text-center px-2">{{ widget.title }}</span>
        <span class="text-[11px] font-medium text-slate-600 dark:text-slate-300 tabular-nums">{{ sizeLabel(widget.id) }}</span>

        <button
          type="button"
          class="absolute bottom-1.5 right-1.5 w-8 h-8 rounded-xl flex items-center justify-center cursor-nwse-resize touch-none btn-theme-primary"
          :title="`Redimensionner ${widget.title}`"
          @pointerdown.stop="startGesture($event, widget.id, 'resize')"
          @pointermove.stop="updateGesture"
          @pointerup.stop="endGesture"
          @pointercancel.stop="cancelGesture"
        >
          <MoveDiagonal2 class="w-4 h-4" />
        </button>
      </div>
    </div>
  </div>
</template>
