/** Dash lengths use document units and scale with the saved width, independent of zoom. */
import type { LinePattern } from '../../bridge/types';
export function linePattern(pattern: LinePattern | undefined, width: number) {
  const unit = Math.max(width, 0.001);
  const lengths =
    pattern === 'dashed'
      ? [6, 3]
      : pattern === 'dotted'
        ? [0, 4]
        : pattern === 'dash_dot'
          ? [6, 3, 0, 3]
          : [];
  return {
    'stroke-dasharray': lengths.length ? lengths.map((n) => n * unit).join(' ') : 'none',
    'stroke-linecap': pattern === 'dotted' || pattern === 'dash_dot' ? 'round' : 'butt',
  };
}
