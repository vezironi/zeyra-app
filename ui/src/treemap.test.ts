import { treemap } from "./treemap";

test("alanlar orantılıdır, kutular taşmaz ve üst üste binmez", () => {
  const values = [500, 300, 120, 50, 20, 10];
  const r = treemap(values, 1.6);
  expect(r).toHaveLength(values.length);
  r.forEach((a, i) => {
    expect((a.w * a.h) / 100).toBeCloseTo(values[i]! / 10, 5);
    expect(a.x).toBeGreaterThanOrEqual(-1e-9);
    expect(a.x + a.w).toBeLessThanOrEqual(100 + 1e-6);
    expect(a.y + a.h).toBeLessThanOrEqual(100 + 1e-6);
    for (const b of r.slice(i + 1)) {
      const apart = a.x + a.w <= b.x + 1e-6 || b.x + b.w <= a.x + 1e-6 || a.y + a.h <= b.y + 1e-6 || b.y + b.h <= a.y + 1e-6;
      expect(apart).toBe(true);
    }
  });
});

test("boş veya sıfır toplam çizilmez", () => {
  expect(treemap([], 1)).toEqual([]);
  expect(treemap([0], 1)).toEqual([]);
});
