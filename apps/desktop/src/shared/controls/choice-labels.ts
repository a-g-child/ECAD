/** Disambiguate identical display names within a chooser without exposing storage keys. */
export function distinctChoiceLabels(labels: string[]) {
  const totals = new Map<string, number>();
  const seen = new Map<string, number>();
  for (const label of labels) totals.set(label, (totals.get(label) ?? 0) + 1);
  return labels.map((label) => {
    const index = (seen.get(label) ?? 0) + 1;
    seen.set(label, index);
    return totals.get(label) === 1 ? label : `${label} (${index} of ${totals.get(label)})`;
  });
}
