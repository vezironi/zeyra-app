import { render } from "@testing-library/react";
import { Activity } from "lucide-react";
import { AppIcon } from "./AppIcon";
import { Tile } from "./Tile";

// Satır ayırıcısı simgenin boyuna göre metnin başladığı yerden çizilir (theme.css, data-icon).
test("simgeler boylarını data-icon ile söyler", () => {
  const { container } = render(
    <>
      <AppIcon src="data:," name="a" size={24} />
      <AppIcon src={null} name="b" />
      <Tile icon={Activity} color="red" size={26} />
    </>,
  );
  expect([...container.children].map((e) => e.getAttribute("data-icon"))).toEqual(["24", "30", "26"]);
});
