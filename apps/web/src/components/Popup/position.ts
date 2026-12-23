type Box = { left: number; right: number; top: number; bottom: number };
type Size = { width: number; height: number };

const GAP = 6;
const MARGIN = 8;

/** Where a popup of `size` goes next to `anchor`: below and in line with its start, unless the
 * window ends there. */
export function place(anchor: Box, size: Size, window: Size): { left: number; top: number } {
  const fitsRight = anchor.left + size.width + MARGIN <= window.width;
  const left = fitsRight ? anchor.left : anchor.right - size.width;
  const below = anchor.bottom + GAP;
  const fitsBelow = below + size.height + MARGIN <= window.height;
  const top = fitsBelow ? below : anchor.top - GAP - size.height;
  return {
    left: Math.max(MARGIN, Math.min(left, window.width - size.width - MARGIN)),
    top: Math.max(MARGIN, top),
  };
}

/** Shows `popup` in front of everything, next to `anchor`. */
export function showNextTo(popup: HTMLElement, anchor: HTMLElement): void {
  popup.showPopover();
  const { left, top } = place(
    anchor.getBoundingClientRect(),
    { width: popup.offsetWidth, height: popup.offsetHeight },
    { width: innerWidth, height: innerHeight }
  );
  popup.style.left = `${left}px`;
  popup.style.top = `${top}px`;
}
