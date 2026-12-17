import { render, screen } from "@testing-library/react";
import { readProgress, ReadProgress } from "./ReadProgress";

const GB = 1024 ** 3;
const disks = [
  { mount: "C:\\", label: "", totalBytes: 500 * GB, freeBytes: 200 * GB },
  { mount: "D:\\", label: "", totalBytes: 1000 * GB, freeBytes: 750 * GB },
];

test("okunan, süren ve önceden ölçülmüş diskleri ayırır", () => {
  const p = readProgress(disks, {
    "C:\\": { mount: "C:\\", finished: true, measuredAt: 100, files: 1000, parts: [] },
    "D:\\": { mount: "D:\\", finished: false, measuredAt: 0, files: 50, parts: [{ kind: "apps", bytes: 10 * GB }, { kind: "unmeasured", bytes: 5 * GB }] },
  }, 100);
  expect(p).toEqual({ files: 1050, bytes: 310 * GB, used: 550 * GB });
  // Okuma başlamadan önce ölçülmüş disk sayılmaz.
  expect(readProgress(disks, { "C:\\": { mount: "C:\\", finished: true, measuredAt: 99, files: 9, parts: [] } }, 100))
    .toEqual({ files: 0, bytes: 0, used: 550 * GB });
});

test("çubuk en çok %99 gösterir ve metni yazar", () => {
  render(<ReadProgress files={128_400} bytes={600 * GB} used={550 * GB} />);
  const bar = screen.getByRole("progressbar", { name: "Okunan" });
  expect(bar).toHaveAttribute("aria-valuenow", "99");
  expect(screen.getByText("128.400 dosya · 600,0 GB okundu")).toBeInTheDocument();
});

test("bu oturumda okunmuş ve bu okumada atlanan disk paydaya girmez", () => {
  // C: açılışta (opened=50) ölçüldü ve dizini var; okuma 100'de başladı, yalnızca D: okunuyor.
  const usage = {
    "C:\\": { mount: "C:\\", finished: true, measuredAt: 60, files: 9, parts: [] },
    "D:\\": { mount: "D:\\", finished: false, measuredAt: 0, files: 5, parts: [{ kind: "apps" as const, bytes: 125 * GB }] },
  };
  expect(readProgress(disks, usage, 100, 50)).toEqual({ files: 5, bytes: 125 * GB, used: 250 * GB });
  // Önceki açılıştan kalan ölçüm (opened öncesi) yeniden okunacaktır; paydada kalır.
  expect(readProgress(disks, { ...usage, "C:\\": { ...usage["C:\\"], measuredAt: 10 } }, 100, 50).used).toBe(550 * GB);
});
