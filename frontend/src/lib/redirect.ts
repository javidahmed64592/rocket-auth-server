/**
 * Whether it's safe to send someone to an address after they log in.
 *
 * It has to be a web page under the domain that the sites share. Checking the domain alone isn't
 * enough, as `javascript://app.example.com/%0a...` has one too, and opening it runs the script.
 */
export function isSafeRedirect(
  url: string | null,
  cookieDomain: string
): url is string {
  if (!url) return false;

  try {
    const { protocol, hostname } = new URL(url, window.location.origin);
    return (
      ["https:", "http:"].includes(protocol) && hostname.endsWith(cookieDomain)
    );
  } catch {
    return false;
  }
}
