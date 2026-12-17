import { act, renderHook, waitFor } from "@testing-library/react";
import { api } from "./api";
import { clearIcons, useIcons } from "./useIcons";

afterEach(() => {
  vi.restoreAllMocks();
  clearIcons();
});

test("istek sürerken yeniden çizilse de simge gelir", async () => {
  let reply: (v: (string | null)[]) => void = () => {};
  vi.spyOn(api, "icons").mockImplementation(() => new Promise((r) => (reply = r)));
  const { result, rerender } = renderHook(({ ids }) => useIcons("app", ids), { initialProps: { ids: ["a"] } });
  rerender({ ids: ["a"] });
  rerender({ ids: ["a"] });
  await act(async () => reply(["data:x"]));
  expect(result.current.a).toBe("data:x");
});

test("başarısız istek sonra yeniden denenir", async () => {
  const icons = vi.spyOn(api, "icons").mockRejectedValueOnce(new Error("yok")).mockResolvedValue(["data:y"]);
  const first = renderHook(() => useIcons("app", ["b"]));
  await waitFor(() => expect(icons).toHaveBeenCalledTimes(1));
  first.unmount();
  const { result } = renderHook(() => useIcons("app", ["b"]));
  await waitFor(() => expect(result.current.b).toBe("data:y"));
});
