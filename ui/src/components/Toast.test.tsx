import { act, fireEvent, render, screen } from "@testing-library/react";
import { api } from "../api";
import type { CleanReport } from "../bindings/CleanReport";
import type { RestoreResult } from "../bindings/RestoreResult";
import { ToastContext, useToastHost } from "./Toast";
import { useContext } from "react";

const GB = 1024 ** 3;
const report = (op: number, n = 4): CleanReport => ({
  op,
  trashedBytes: n * GB,
  unlocated: 0,
  results: Array.from({ length: n }, (_, i) => ({ itemId: `${i}`, displayPath: `${i}`, bytes: GB, outcome: { status: "trashed" } })),
});
const restored = (kind: RestoreResult["outcome"]["kind"]): RestoreResult[] =>
  [{ record: 1, displayPath: "x", outcome: { kind } as RestoreResult["outcome"] }];

function Trigger({ r, onUndone }: { r: CleanReport; onUndone: () => void }) {
  const toast = useContext(ToastContext);
  return <button onClick={() => toast.moved(r, onUndone)}>{`taşı ${r.op}`}</button>;
}
function Harness(props: { reports: CleanReport[]; onUndone?: () => void; onHistory?: () => void }) {
  const host = useToastHost(props.onHistory ?? (() => {}));
  return (
    <ToastContext value={host.toast}>
      {props.reports.map((r) => (
        <Trigger key={r.op} r={r} onUndone={props.onUndone ?? (() => {})} />
      ))}
      {host.view}
    </ToastContext>
  );
}

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

const toast = () => screen.queryByRole("group", { name: "Bildirim" });

test("taşımadan sonra bildirim çıkar ve 8 sn sonra kaybolur", () => {
  render(<Harness reports={[report(7)]} />);
  fireEvent.click(screen.getByText("taşı 7"));
  expect(toast()).toHaveTextContent("Çöpe taşındı");
  expect(toast()).toHaveTextContent("4,0 GB · 4 öğe");
  act(() => void vi.advanceTimersByTime(7900));
  expect(toast()).not.toBeNull();
  act(() => void vi.advanceTimersByTime(200));
  expect(toast()).toBeNull();
});

test("hiçbir şey taşınmadıysa bildirim çıkmaz", () => {
  const r = report(7, 1);
  r.results[0]!.outcome = { status: "skipped", reason: "inUse" } as never;
  render(<Harness reports={[r]} />);
  fireEvent.click(screen.getByText("taşı 7"));
  expect(toast()).toBeNull();
});

test("fare üstündeyken süre durur", () => {
  render(<Harness reports={[report(7)]} />);
  fireEvent.click(screen.getByText("taşı 7"));
  fireEvent.mouseEnter(toast()!);
  act(() => void vi.advanceTimersByTime(10_000));
  expect(toast()).not.toBeNull();
  fireEvent.mouseLeave(toast()!);
  act(() => void vi.advanceTimersByTime(8000));
  expect(toast()).toBeNull();
});

test("Geri al restore çağırır ve sonucu yazar", async () => {
  const restore = vi.spyOn(api, "restore").mockResolvedValue(restored("restored"));
  const onUndone = vi.fn();
  render(<Harness reports={[report(7)]} onUndone={onUndone} />);
  fireEvent.click(screen.getByText("taşı 7"));
  await act(async () => fireEvent.click(screen.getByRole("button", { name: "Taşımayı geri al" })));
  expect(restore).toHaveBeenCalledWith(7, "skip");
  expect(toast()).toHaveTextContent("Geri yüklendi");
  expect(onUndone).toHaveBeenCalledTimes(1);
  expect(screen.queryByRole("button", { name: "Taşımayı geri al" })).toBeNull();
});

test("kısmen geri gelince Geçmiş bağlantısı çıkar", async () => {
  vi.spyOn(api, "restore").mockResolvedValue(restored("collision"));
  const onHistory = vi.fn();
  render(<Harness reports={[report(7)]} onHistory={onHistory} />);
  fireEvent.click(screen.getByText("taşı 7"));
  await act(async () => fireEvent.click(screen.getByRole("button", { name: "Taşımayı geri al" })));
  expect(toast()).toHaveTextContent("Bir kısmı geri yüklenemedi");
  fireEvent.click(screen.getByRole("button", { name: "Geçmiş'te gör" }));
  expect(onHistory).toHaveBeenCalled();
  expect(toast()).toBeNull();
});

test("yeni bildirim eskisinin yerini alır", async () => {
  const restore = vi.spyOn(api, "restore").mockResolvedValue(restored("restored"));
  render(<Harness reports={[report(7), report(8)]} />);
  fireEvent.click(screen.getByText("taşı 7"));
  fireEvent.click(screen.getByText("taşı 8"));
  expect(screen.getAllByRole("group", { name: "Bildirim" })).toHaveLength(1);
  await act(async () => fireEvent.click(screen.getByRole("button", { name: "Taşımayı geri al" })));
  expect(restore).toHaveBeenCalledWith(8, "skip");
});

test("Esc ve kapat düğmesi bildirimi kapatır", () => {
  render(<Harness reports={[report(7)]} />);
  fireEvent.click(screen.getByText("taşı 7"));
  fireEvent.keyDown(window, { key: "Escape" });
  expect(toast()).toBeNull();
  fireEvent.click(screen.getByText("taşı 7"));
  fireEvent.click(screen.getByRole("button", { name: "Kapat" }));
  expect(toast()).toBeNull();
});

test("açık pencere ya da metin kutusundaki Esc bildirimi kapatmaz", () => {
  render(
    <>
      <Harness reports={[report(7)]} />
      <input aria-label="arama" />
    </>,
  );
  fireEvent.click(screen.getByText("taşı 7"));
  fireEvent.keyDown(screen.getByLabelText("arama"), { key: "Escape" });
  expect(toast()).not.toBeNull();
  const d = document.createElement("dialog");
  d.setAttribute("open", "");
  document.body.append(d);
  fireEvent.keyDown(window, { key: "Escape" });
  expect(toast()).not.toBeNull();
  d.remove();
});

test("odaklı düğme kaybolunca bildirimin süresi yine işler", async () => {
  vi.spyOn(api, "restore").mockResolvedValue(restored("restored"));
  render(<Harness reports={[report(7)]} />);
  fireEvent.click(screen.getByText("taşı 7"));
  const undo = screen.getByRole("button", { name: "Taşımayı geri al" });
  fireEvent.focus(undo);
  await act(async () => fireEvent.click(undo));
  act(() => void vi.advanceTimersByTime(8100));
  expect(toast()).toBeNull();
});

test("canlı bölge baştan beri sayfadadır; bildirim onun içine gelir", () => {
  render(<Harness reports={[report(7)]} />);
  const region = screen.getByRole("status");
  expect(region).toBeEmptyDOMElement();
  fireEvent.click(screen.getByText("taşı 7"));
  expect(region).toContainElement(screen.getByRole("group", { name: "Bildirim" }));
});

test("Geri al'dan sonra fare hâlâ üstündeyse bildirim kapanmaz", async () => {
  vi.spyOn(api, "restore").mockResolvedValue(restored("restored"));
  render(<Harness reports={[report(7)]} />);
  fireEvent.click(screen.getByText("taşı 7"));
  fireEvent.mouseEnter(toast()!);
  await act(async () => fireEvent.click(screen.getByRole("button", { name: "Taşımayı geri al" })));
  act(() => void vi.advanceTimersByTime(10_000));
  expect(toast()).not.toBeNull();
});
