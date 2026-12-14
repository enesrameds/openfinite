import { useAppBootstrap } from "./hooks/useAppBootstrap";
import { AppShell } from "./layouts/AppShell";
import { WidgetApp } from "./pages/WidgetPage";

const isWidget =
  new URLSearchParams(window.location.search).get("widget") === "1";

export default function App() {
  useAppBootstrap();
  return isWidget ? <WidgetApp /> : <AppShell />;
}
