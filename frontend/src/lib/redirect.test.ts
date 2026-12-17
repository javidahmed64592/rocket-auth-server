import { expect, test } from "vitest";

import { isSafeRedirect } from "@/lib/redirect";

const DOMAIN = ".lab.home.arpa";

test.each([
  "https://app.lab.home.arpa",
  "https://app.lab.home.arpa/page?query=1",
  "http://app.lab.home.arpa/",
])("allows %s", (url) => {
  expect(isSafeRedirect(url, DOMAIN)).toBe(true);
});

test.each([
  null,
  "",
  "https://evil.example/",
  "https://app.lab.home.arpa.evil.example/",
  "https://evil-lab.home.arpa/",
  "//evil.example/",
  "https://app.lab.home.arpa@evil.example/",
  "javascript:alert(1)",
  "javascript://app.lab.home.arpa/%0aalert(1)",
  "data://app.lab.home.arpa/,text",
  "https://",
])("refuses %s", (url) => {
  expect(isSafeRedirect(url, DOMAIN)).toBe(false);
});
