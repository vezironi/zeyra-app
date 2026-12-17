import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { Select } from "./Select";

const options = [
  { value: "", label: "Sistem dili" },
  { value: "tr", label: "Türkçe" },
  { value: "en", label: "English" },
];
function Harness({ onPick }: { onPick: (v: string) => void }) {
  const [v, set] = useState("");
  return (
    <>
      <Select label="Dil" value={v} options={options} onChange={(x) => (set(x), onPick(x))} />
      <button>dışarısı</button>
    </>
  );
}

test("seçim menüsü fareyle açılır, seçer ve kapanır", async () => {
  const pick = vi.fn();
  render(<Harness onPick={pick} />);
  const user = userEvent.setup();
  await user.click(screen.getByRole("combobox", { name: "Dil" }));
  expect(screen.getByRole("option", { name: "Sistem dili" })).toHaveAttribute("aria-selected", "true");
  await user.click(screen.getByRole("option", { name: "English" }));
  expect(pick).toHaveBeenCalledWith("en");
  expect(screen.queryByRole("listbox")).toBeNull();
  expect(screen.getByRole("combobox")).toHaveTextContent("English");
});

test("seçim menüsü yalnızca klavyeyle kullanılabilir", async () => {
  const pick = vi.fn();
  render(<Harness onPick={pick} />);
  const user = userEvent.setup();
  await user.tab();
  await user.keyboard("{ArrowDown}{ArrowDown}{Enter}");
  expect(pick).toHaveBeenLastCalledWith("tr");
  expect(screen.getByRole("combobox")).toHaveFocus();
  await user.keyboard("{Enter}{End}{Escape}");
  expect(pick).toHaveBeenCalledTimes(1);
  expect(screen.queryByRole("listbox")).toBeNull();
  await user.keyboard("e");
  await user.keyboard("{Enter}");
  expect(pick).toHaveBeenLastCalledWith("en");
});

test("dışarı tıklayınca seçmeden kapanır", async () => {
  const pick = vi.fn();
  render(<Harness onPick={pick} />);
  const user = userEvent.setup();
  await user.click(screen.getByRole("combobox"));
  await user.click(screen.getByRole("button", { name: "dışarısı" }));
  expect(screen.queryByRole("listbox")).toBeNull();
  expect(pick).not.toHaveBeenCalled();
});

test("aç/kapa düğmesi Boşluk ile değişir, kapalıyken değişmez", async () => {
  const { Switch } = await import("./Switch");
  const change = vi.fn();
  const user = userEvent.setup();
  const { rerender } = render(<Switch label="Slack" checked onChange={change} />);
  const sw = screen.getByRole("switch", { name: "Slack" });
  expect(sw).toHaveAttribute("aria-checked", "true");
  sw.focus();
  await user.keyboard(" ");
  expect(change).toHaveBeenCalledWith(false);
  change.mockClear();
  rerender(<Switch label="Slack" checked disabled onChange={change} />);
  await user.click(screen.getByRole("switch", { name: "Slack" }));
  expect(change).not.toHaveBeenCalled();
});

test("kenar çubuğu gruplara ayrılır, Geçmiş ve Ayarlar altta kalır", async () => {
  const { Sidebar } = await import("./Sidebar");
  render(<Sidebar current="home" found={null} onGo={() => {}} />);
  const group = (name: string) => screen.getByRole("group", { name });
  const names = (name: string) => within(group(name)).getAllByRole("button").map((b) => b.textContent);
  expect(names("Genel")).toEqual(["Ana Sayfa", "Akıllı Bakım"]);
  expect(names("Temizlik")).toEqual(["Temizlik", "Büyük Dosyalar", "Kopyalar", "Disk Haritası"]);
  expect(names("Bilgisayar")).toEqual(["Bilgisayar Sağlığı", "Uygulamalar", "Koruma ve Gizlilik"]);
  expect(within(screen.getByRole("navigation")).getAllByRole("button").slice(-2).map((b) => b.textContent)).toEqual(["Geçmiş", "Ayarlar"]);
});
