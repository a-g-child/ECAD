// NBS Circular 31, American Wire Gage. Areas are rounded once to the project's µm² resolution.
export const gauges = Array.from({ length: 44 }, (_, i) => {
  const n = i - 3;
  return {
    name: n < 0 ? 1 - n + '/0' : String(n),
    area: Number(((Math.PI / 4) * (0.127 * 92 ** ((36 - n) / 39)) ** 2).toFixed(6)),
  };
});
export function nearestGauge(area: number) {
  return area >= gauges.at(-1)!.area && area <= gauges[0].area
    ? gauges.reduce((a, b) =>
        Math.abs(Math.log(b.area / area)) < Math.abs(Math.log(a.area / area)) ? b : a,
      )
    : undefined;
}
