// SPDX-License-Identifier: GPL-3.0-or-later
import "@fontsource-variable/inter";
import "@fontsource-variable/jetbrains-mono";
import "./tokens.css";
import { mount } from "svelte";

if (import.meta.env.DEV) {
  const { installDevMock } = await import("./lib/devmock");
  installDevMock();
}
import { getCurrentWebview } from "@tauri-apps/api/webview";
import Drop from "./Drop.svelte";
import * as ipc from "./lib/ipc";
import { ms } from "./lib/motion";
import type { PresetView, QueueMode, RowView, SettingsView } from "./lib/types";

/** How long "3 added" holds before it fades (the Motion artboard). */
const HOLD_MS = 1000;

const target = document.getElementById("app");
if (!target) throw new Error("no #app element");
const props = $state({
  listenDrag: (h: (e: { payload: { type: string; paths?: string[] } }) => void) =>
    getCurrentWebview().onDragDropEvent((e) => h(e as unknown as { payload: { type: string; paths?: string[] } })),
  onDrop: (paths: string[]) => { ipc.dropPaths(paths).then((rows) => flash(rows.length)); },
  running: 0,
  mode: "convert" as QueueMode,
  preset: null as PresetView | null,
  added: 0,
  listenHover: (h: (e: { inside: boolean; photos: boolean }) => void) => ipc.onDropHover(h),
  onHide: () => { ipc.toggleDropWindow(); },
});

/** "N added" for a second after a drop; drops in that second add up. */
let timer: ReturnType<typeof setTimeout> | null = null;
function flash(n: number) {
  if (n <= 0) return;
  props.added += n;
  if (timer) clearTimeout(timer);
  timer = setTimeout(() => { props.added = 0; timer = null; }, HOLD_MS + ms("--duration-change"));
}

let all: PresetView[] = [];
let chosen: string | null = null;
const follow = (s: SettingsView | null) => {
  if (!s) return;
  props.mode = s.mode;
  chosen = s.preset;
  props.preset = all.find((p) => p.id === chosen) ?? null;
};
const usePresets = (p: PresetView[]) => { all = p; props.preset = all.find((x) => x.id === chosen) ?? null; };
ipc.presets().then(usePresets);
ipc.onPresets(usePresets);
ipc.getSettings().then(follow);
ipc.onSettings(follow);
// A promised file dropped on the panel (Photos, Mail): counted as it starts.
ipc.onPanelAdded((n) => flash(n));

const rows = new Map<number, RowView>();
const count = () => { props.running = [...rows.values()].filter((r) => r.state === "running").length; };
ipc.queueRows().then((all) => { all.forEach((r) => rows.set(r.id, r)); count(); });
ipc.onRow((r) => { const old = rows.get(r.id); if (!old || old.rev <= r.rev) rows.set(r.id, r); count(); });
// The dev mock's look at the confirmation (`drop.html?state=added`).
if (import.meta.env.DEV && new URLSearchParams(location.search).get("state") === "added") props.added = 3;
export default mount(Drop, { target, props });
