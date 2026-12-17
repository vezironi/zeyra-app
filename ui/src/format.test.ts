import { formatBytes } from "./format";
import { en } from "./i18n/en";
import { tr } from "./i18n/tr";

test("boyutlar 1024 tabanında ve dile göre yazılır", () => {
  expect(formatBytes(6_549_825_126, "tr")).toBe("6,1 GB");
  expect(formatBytes(6_549_825_126, "en")).toBe("6.1 GB");
  expect(formatBytes(512, "tr")).toBe("512 B");
  expect(formatBytes(1536 * 1024, "tr")).toBe("1,5 MB");
  // Yukarı yuvarlayıp "1.024 MB" demesin.
  expect(formatBytes(1024 ** 3 - 1, "tr")).toBe("1,0 GB");
});

test("iki dilin anahtarları aynı", () => {
  const keys = (o: object, p = ""): string[] =>
    Object.entries(o).flatMap(([k, v]) => (v && typeof v === "object" ? keys(v, `${p}${k}.`) : [`${p}${k}`]));
  expect(keys(en).sort()).toEqual(keys(tr).sort());
});
