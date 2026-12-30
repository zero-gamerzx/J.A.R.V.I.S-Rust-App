// One axis of readWindowState from apps/desktop/electron/main.cjs.
export function visibleAxis(x: number, width: number, origin: number, extent: number): boolean {
  return Math.min(x + width, origin + extent) - Math.max(x, origin) >= 48
}
