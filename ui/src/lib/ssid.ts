/**
 * Campus APs often publish the same network under band-suffixed names.
 * Keep this in sync with `ssid_matches` in konneva-types and the Android
 * service so the wizard and the supervisor agree on what counts as the same
 * network.
 */
export function ssidMatches(configured: string, current: string): boolean {
  if (configured.trim().toLowerCase() === current.trim().toLowerCase()) return true;

  const expected = ssidBase(configured);
  const actual = ssidBase(current);
  return expected.length >= 4 && expected === actual;
}

function ssidBase(value: string): string {
  let text = value.trim().toLowerCase();
  text = text.replace(/\([^)]*\)\s*$/, "");
  text = text
    .replace(/2\.4 ghz/g, "2.4g")
    .replace(/5 ghz/g, "5g")
    .replace(/2\.4ghz/g, "2.4g")
    .replace(/5ghz/g, "5g");

  const tokens = text.match(/[a-z0-9.]+/g) ?? [];
  while (["5g", "2g", "2.4g", "ghz"].includes(tokens[tokens.length - 1] ?? "")) {
    tokens.pop();
  }
  return tokens.join(" ");
}
