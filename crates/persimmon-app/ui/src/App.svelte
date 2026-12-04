<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- The main window: toolbar, queue, status bar (canvas "macOS — Main window"). -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import Toolbar from "./components/Toolbar.svelte";
  import TitleBar from "./components/TitleBar.svelte";
  import QueueRow from "./components/QueueRow.svelte";
  import CombineRow from "./components/CombineRow.svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import EmptyState from "./components/EmptyState.svelte";
  import IntroCard from "./components/IntroCard.svelte";
  import { rowToCancel, upsert as merge, without } from "./lib/rows";
  import StatusBar from "./components/StatusBar.svelte";
  import ConfirmQuit from "./components/ConfirmQuit.svelte";
  import HistoryView from "./components/HistoryView.svelte";
  import WatchView from "./components/WatchView.svelte";
  import RuleEditor from "./components/RuleEditor.svelte";
  import { midnight, summary, workingRules } from "./lib/watch";
  import HistoryToolbar from "./components/HistoryToolbar.svelte";
  import WatchToolbar from "./components/WatchToolbar.svelte";
  import * as ipc from "./lib/ipc";
  import { appliedMessage, cantBecomeMessage, modeChangeMessage, noteMessage, plural, size } from "./lib/format";
  import { controlFor, primary } from "./lib/toolbar";
  import { FILTER_FROM, shown } from "./lib/filter";
  import { menuState } from "./lib/menu";
  import QueueBar from "./components/QueueBar.svelte";
  import { MessageSlot } from "./lib/messages.svelte";
  import { lastUndoable as newestUndoable, undoMessage } from "./lib/undo";
  import { clicked, moved, shownRow } from "./lib/selection";
  import { queueOwnsKey } from "./lib/keys";
  import type { BatchView, FixAction, FormatId, HistoryFilter, Quality, NotificationsState, PresetView, QueueMode, Rule, RowId, RowView, RuleDraftView, RuleView, SettingsView, Shown, UndoReport } from "./lib/types";

  let rows: RowView[] = $state([]);
  let selected: RowId[] = $state([]);
  let anchor: RowId | null = $state(null);
  let targets: FormatId[] = $state([]);
  /** The status bar's one message (spec D4). */
  const messages = new MessageSlot();
  let confirmQuit = $state(false);
  let quitRules = $state(0);
  let focusBatch: string | null = $state(null);
  // A notification's batch is shown once: leaving History forgets it.
  $effect(() => { if (view !== "history") focusBatch = null; });
  let settings = $state<SettingsView | null>(null);
  /** The card that introduces the wheel (UI-44): on first run, or as a tip
   * for someone who had Persimmon before it. Decided once, when the
   * settings first arrive, so its confirmation stays after an answer. */
  let intro: "first-run" | "upgrade" | null = $state(null);
  /** Once answered, the card goes for good when files arrive: an emptied
   * queue doesn't ask again. */
  let answered = $state(false);
  $effect(() => { if (answered && rows.length) intro = null; });
  const mode: QueueMode = $derived(settings?.mode ?? "convert");
  let picking = false;
  let presets: PresetView[] = $state([]);
  let view: "queue" | "history" | "watch" = $state("queue");
  let rules: RuleView[] = $state([]);
  let notifications: NotificationsState = $state("allowed");
  let editor: { draft: RuleDraftView; isNew: boolean; askFolder?: boolean } | null = $state(null);
  let watchTargets: FormatId[] = $state([]);
  let loginError: string | null = $state(null);
  /** Rules on and working: one that can't watch its folder isn't counted (UI-39). */
  const activeRules = $derived(workingRules(rules));
  let batches: BatchView[] = $state([]);
  let historyText = $state("");
  let historyFilter: HistoryFilter = $state("all");
  let report: UndoReport | null = $state(null);
  /** Whether the newest batch can still be undone, for the status bar. */
  let lastUndoable = $state(false);

  /** The watch rule with focus in Watch folders, for Scan Now and Pause. */
  let focusedRule: string | null = $state(null);
  // Leaving Watch folders forgets the rule: its card is gone, and its blur with it.
  $effect(() => { if (view !== "watch") focusedRule = null; });
  const ruleFocus = $derived.by(() => {
    const r = view === "watch" ? rules.find((x) => x.id === focusedRule) : undefined;
    return r ? { paused: !r.enabled } : null;
  });
  // The menu bar follows the window (UI-07): never wrong for longer than one
  // action, and sent only when it changes (not on every progress tick).
  const menu = $derived(menuState({
    rows, selected, anchor, view, mode, preset: settings?.preset ?? null, undoable: lastUndoable, rule: ruleFocus,
  }));
  let sentMenu = "";
  $effect(() => {
    const next = JSON.stringify(menu);
    if (next !== sentMenu) { sentMenu = next; ipc.setMenuState(JSON.parse(next)); }
  });

  /** A menu item the window carries out (src/menu.rs routes it here): the
   * same function its shortcut runs. */
  function onMenuItem(id: string) {
    // Nothing acts behind the quit question or the rule editor.
    if (confirmQuit || editor) return;
    if (id.startsWith("preset:")) return void choosePreset(id.slice("preset:".length));
    switch (id) {
      case "add-files": return void pick();
      case "new-rule": view = "watch"; refreshWatch(); return void newRule();
      case "mode-convert": case "mode-compress": case "mode-extract": case "mode-combine":
        return void chooseMode(id.slice("mode-".length) as QueueMode);
      case "start": if (start.enabled) ipc.start(); return;
      case "cancel": { const r = rowToCancel(rows, anchor); if (r) ipc.cancelRow(r.id); return; }
      case "cancel-all": return void cancelAll();
      case "retry": chosen().filter((r) => (r.state === "failed" || r.state === "cancelled") && r.inputs.length > 0).forEach((r) => ipc.retryRow(r.id)); return;
      case "reveal": chosen().filter((r) => r.state === "done").forEach((r) => reveal(ipc.revealRow(r.id))); return;
      case "clear-finished": return void clearFinished();
      case "scan-now": if (focusedRule) scanRule(focusedRule); return;
      case "pause-rule": {
        const r = rules.find((x) => x.id === focusedRule);
        if (r) ipc.toggleRule(r.id, !r.enabled).then((v) => (rules = v));
        return;
      }
      // View items set the view, never toggle it (ruling 6).
      case "view-queue": view = "queue"; return;
      case "view-history": view = "history"; return void refreshHistory();
      case "view-watch": view = "watch"; return void refreshWatch();
    }
  }

  /** The filter past twenty rows (UI-21): what's shown is what's acted on. */
  let filter = $state("");
  const visible = $derived(shown(rows, filter));
  // The field shows while it holds text, so a filter that hides every row
  // can always be cleared; an empty queue clears it.
  $effect(() => { if (rows.length === 0 && filter) filter = ""; });
  // A selected row the filter hides leaves the selection.
  $effect(() => {
    const ids = new Set(visible.map((r) => r.id));
    if (selected.some((id) => !ids.has(id))) selected = selected.filter((id) => ids.has(id));
  });
  /** The rows the toolbar acts on: the selection, else every row shown. */
  const scope = $derived(selected.length ? selected : visible.map((r) => r.id));
  /** The toolbar's control for those rows' job, and what Start will do (D3). */
  const control = $derived(controlFor(rows, scope, mode));
  const start = $derived(primary(rows, mode));
  /** Files still coming have no size yet: the total leaves them out (UI-33). */
  const arrived = $derived(rows.filter((r) => r.state !== "receiving"));
  const total = $derived(arrived.length ? `${plural(arrived.length, "file")} · ${size(arrived.reduce((n, r) => n + r.size, 0))}` : null);

  /** The rows there when the window opened: they don't fade in (UI-24). */
  let opening: Set<RowId> | null = $state(null);
  const fresh = (id: RowId) => opening !== null && !opening.has(id);

  // A row a notification or the wheel pointed at before it arrived.
  let pendingRow: RowId | null = null;
  function upsert(row: RowView) {
    rows = merge(rows, row);
    if (row.id === pendingRow) showRow(row.id);
  }
  /** Select the row `id` points at and bring it into view. */
  function showRow(id: RowId) {
    pendingRow = null;
    const shown = shownRow(rows.map((r) => r.id), id);
    if (!shown) return;
    ({ selected, anchor } = shown);
    requestAnimationFrame(() => document.getElementById(`row-${id}`)?.scrollIntoView({ block: "nearest" }));
  }

  /** The open panel, once at a time: a repeated ⌘O or a second click while
   * it's open does nothing. */
  async function pick() {
    if (picking) return;
    picking = true;
    try { (await ipc.pickFiles()).forEach(upsert); } finally { picking = false; }
  }

  async function chooseMode(m: QueueMode) {
    const changed = m !== mode;
    settings = await ipc.setMode(m);
    view = "queue";
    // Rows already here keep their job: say so once (spec D3).
    const waiting = rows.filter((r) => r.state === "queued" || r.state === "receiving").length;
    if (changed && waiting) messages.show({ kind: "note", text: modeChangeMessage(m, waiting) });
  }

  /** A preset becomes active for new files and applies to the selected
   * rows, or every row when none is selected (spec D4). */
  async function choosePreset(id: string) {
    settings = await ipc.usePreset(id);
    view = "queue";
    const ids = $state.snapshot(scope);
    if (!ids.length) return;
    const changed = await ipc.applyPreset(ids, id);
    changed.forEach(upsert);
    const misfits = changed.filter((r) => r.state === "failed").length;
    const name = presets.find((p) => p.id === id)?.name ?? "";
    if (misfits) messages.show({ kind: "note", text: `${plural(misfits, "file")} ${misfits === 1 ? "doesn't" : "don't"} fit ${name}` });
    else if (changed.length) messages.show({ kind: "confirmation", text: appliedMessage(name, changed.length) });
  }

  async function refreshWatch() {
    rules = await ipc.watchRules(midnight(new Date()));
    notifications = await ipc.notifications();
  }

  /** A new rule: pick its folder, then edit it before it's saved. */
  async function newRule() {
    const folder = await ipc.pickWatchFolder();
    if (!folder) return;
    watchTargets = await ipc.watchTargets();
    const target = watchTargets.includes("webp") ? "webp" : (watchTargets[0] ?? "webp");
    editor = { draft: await ipc.newRule(folder, target), isNew: true };
  }

  async function editRule(id: string, askFolder = false) {
    const v = rules.find((r) => r.id === id);
    if (!v) return;
    watchTargets = await ipc.watchTargets();
    const rule: Rule = { id: v.id, folder: v.folder, target: v.target, preset: v.preset, patterns: v.patterns, results: v.results,
      done: v.done, recursive: v.recursive, settle: v.settle, notifyEach: v.notifyEach, enabled: v.enabled };
    const labels = { folder: v.folderLabel, results: v.resultsLabel, done: v.doneLabel };
    editor = { draft: { rule, command: v.command, existing: 0, labels }, isNew: false, askFolder };
  }

  /** Scan now, and what it found (UI-52; the Messages artboard). */
  async function scanRule(id: string) {
    const found = await ipc.scanRule(id);
    const where = rules.find((r) => r.id === id)?.folderLabel;
    if (found === null || !where) return;
    messages.show(found > 0
      ? { kind: "confirmation", text: `Found ${plural(found, "new file")} in ${where}` }
      : { kind: "note", text: `Nothing new in ${where}` });
  }

  async function saveRule(rule: Rule, existing: boolean): Promise<Shown | null> {
    try { rules = await ipc.saveRule(rule, existing); editor = null; return null; } catch (e) { return e as Shown; }
  }

  async function startAtLogin(on: boolean) {
    try { settings = await ipc.setStartAtLogin(on); loginError = null; } catch (e) { loginError = String(e); }
  }

  async function refreshHistory() {
    batches = await ipc.history(historyText, historyFilter);
    lastUndoable = newestUndoable(await ipc.history("", "all"));
  }

  async function undo(id: string | null) {
    showReport(id ? await ipc.undoBatch(id) : await ipc.undoLast());
    await refreshHistory();
  }

  function showReport(r: UndoReport | null) {
    report = r;
    if (r) messages.show({ kind: r.skipped.length ? "note" : "confirmation", text: undoMessage(r) });
  }

  /** Reveal in Finder, or say why it can't. */
  async function reveal(next: Promise<string | null>) {
    const why = await next;
    if (why) messages.show({ kind: "note", text: why });
  }

  function reorder(id: RowId, from: number, to: number) {
    ipc.reorderInput(id, from, to).then((r) => r && upsert(r));
  }

  function removeInput(id: RowId, index: number) {
    ipc.removeInput(id, index).then((r) => { if (r) upsert(r); else rows = without(rows, [id]); });
  }

  $effect(() => {
    const ids = $state.snapshot(scope);
    ipc.targets(ids).then((t) => (targets = t), () => (targets = []));
  });

  async function add(paths: string[]) {
    if (paths.length) (await ipc.addPaths(paths)).forEach(upsert);
  }

  async function pickTarget(to: FormatId) {
    const result = await ipc.setTarget($state.snapshot(scope), to);
    result.changed.forEach(upsert);
    if (result.skipped) messages.show({ kind: "note", text: cantBecomeMessage(result.skipped, to) });
  }

  /** Done, already small and cancelled rows among those shown go; failed
   * ones stay, since they need action. */
  async function clearFinished() {
    const ids = visible.filter((r) => FINISHED.includes(r.state)).map((r) => r.id);
    if (!ids.length) return;
    const gone = await ipc.clearFinished(ids);
    rows = without(rows, gone);
    selected = selected.filter((id) => !gone.includes(id));
  }

  async function cancelAll() {
    const n = await ipc.cancelAll();
    if (n) messages.show({ kind: "confirmation", text: `Cancelled ${plural(n, "file")}` });
  }

  async function setQuality(q: Quality) {
    (await ipc.setQuality($state.snapshot(scope), q)).forEach(upsert);
  }

  async function remove(ids: RowId[]) {
    const gone = await ipc.removeRows(ids);
    rows = without(rows, gone);
    selected = selected.filter((id) => !gone.includes(id));
  }

  let grid: HTMLDivElement | undefined = $state();
  /** The grid has focus, reached by the keyboard: its active row draws the
   * focus ring (UI-04). A click focuses it too, but shows no ring. */
  let gridFocus = $state(false);
  let keyboard = $state(false);
  const ringOn = (id: RowId) => gridFocus && keyboard && anchor === id;
  function select(id: RowId, mode: "replace" | "range" | "toggle") {
    ({ selected, anchor } = clicked(visible.map((r) => r.id), { selected, anchor }, id, mode));
    // Back to the grid, even from a row's button: VoiceOver follows the
    // grid's active row only while the grid has focus.
    grid?.focus();
  }

  /** A failure's fix, done from its link (UI-12). */
  async function fix(id: RowId, action: FixAction) {
    if (action === "remove") return remove([id]);
    if (action === "chooseOutputFolder") return ipc.openSettings();
    if (action === "install") return ipc.openHelp("install");
    // Pick a format: this row alone, then the toolbar's picker.
    selected = [id]; anchor = id;
    await tick();
    document.querySelector<HTMLSelectElement>(".toolbar select")?.focus();
  }

  function move(by: number, extend: boolean) {
    ({ selected, anchor } = moved(visible.map((r) => r.id), { selected, anchor }, by, extend));
  }

  const chosen = () => rows.filter((r) => selected.includes(r.id));
  const FINISHED: RowView["state"][] = ["done", "notSmaller", "cancelled"];
  const canClear = $derived(visible.some((r) => FINISHED.includes(r.state)));
  const canCancel = $derived(rows.some((r) => r.state === "running" || r.state === "receiving"));

  function onKey(e: KeyboardEvent) {
    if (!queueOwnsKey(e, confirmQuit)) return;
    const cmd = e.metaKey;
    if (cmd && e.ctrlKey && ["1", "2", "3", "4"].includes(e.key)) {
      e.preventDefault();
      chooseMode((["convert", "compress", "extract", "combine"] as const)[Number(e.key) - 1]);
    }
    else if (cmd && !e.ctrlKey && /^[1-9]$/.test(e.key)) {
      const p = presets.find((x) => x.shortcut === Number(e.key));
      if (p) { e.preventDefault(); choosePreset(p.id); }
    }
    else if (view !== "queue" && e.key === "Escape" && !editor) { view = "queue"; }
    else if (cmd && e.key === "o") { e.preventDefault(); if (!e.repeat) pick(); }
    else if (cmd && e.key === "Enter") { e.preventDefault(); if (start.enabled) ipc.start(); }
    else if (cmd && e.key === "a") { e.preventDefault(); selected = visible.map((r) => r.id); }
    else if (cmd && e.shiftKey && e.code === "KeyK") { e.preventDefault(); clearFinished(); }
    else if (cmd && e.altKey && e.code === "Period") { e.preventDefault(); cancelAll(); }
    else if (cmd && e.key === ".") { e.preventDefault(); const r = rowToCancel(rows, anchor); if (r) ipc.cancelRow(r.id); }
    else if (cmd && e.shiftKey && e.key.toLowerCase() === "r") { e.preventDefault(); chosen().filter((r) => r.state === "done").forEach((r) => reveal(ipc.revealRow(r.id))); }
    else if (cmd && e.key === "r") { e.preventDefault(); chosen().filter((r) => (r.state === "failed" || r.state === "cancelled") && r.inputs.length > 0).forEach((r) => ipc.retryRow(r.id)); }
    else if (e.key === "Backspace" || e.key === "Delete") { if (selected.length) { e.preventDefault(); remove(selected); } }
    else if (e.key === "ArrowDown") { e.preventDefault(); move(1, e.shiftKey); }
    else if (e.key === "ArrowUp") { e.preventDefault(); move(-1, e.shiftKey); }
    else if (e.key === "Escape") { selected = []; anchor = null; }
  }

  onMount(() => {
    ipc.queueRows().then((r) => { r.forEach(upsert); opening = new Set(rows.map((x) => x.id)); });
    ipc.getSettings().then((s) => {
      settings = s;
      intro = !s ? null : s.newInstall ? (s.firstRunSeen ? null : "first-run") : (!s.wheelTipSeen && !s.wheel ? "upgrade" : null);
    });
    ipc.presets().then((p) => (presets = p));
    refreshHistory();
    refreshWatch();
    const off = [
      ipc.onWatch(() => refreshWatch()),
      ipc.onHistory(() => refreshHistory()),
      ipc.onHistoryCleared(() => refreshHistory()),
      ipc.onPresets((p) => (presets = p)),
      ipc.onQueueNote((note) => messages.show({ kind: "note", text: noteMessage(note) })),
      // ⌥⌘Z is the Edit menu's (Undo Last Batch), from any window.
      ipc.onUndoReport((r) => { showReport(r); refreshHistory(); }),
      ipc.onRow(upsert),
      ipc.onMenu(onMenuItem),
      ipc.onConfirmQuit((p) => { quitRules = p?.rules ?? 0; confirmQuit = true; }),
      // A notification's Undo opens History at that batch (spec D9).
      // A file from the wheel or the drop window that needs the person (UI-34).
      ipc.onShowRow(({ id, note }) => {
        view = "queue";
        filter = "";
        // Its row may still be on its way.
        if (rows.some((r) => r.id === id)) showRow(id);
        else pendingRow = id;
        if (note) messages.show({ kind: "note", text: note });
      }),
      ipc.onShowBatch((id) => { historyText = ""; historyFilter = "all"; focusBatch = id; view = "history"; refreshHistory(); }),
      ipc.onSettings((s) => (settings = s)),
      getCurrentWebview().onDragDropEvent((e) => {
        if (e.payload.type === "drop") add(e.payload.paths);
      }),
    ];
    return () => off.forEach((p) => p.then((f) => f()));
  });
</script>

<!-- The next action in the window clears a confirmation or a note; capture,
     so the action that shows a message runs after and keeps it. -->
<svelte:window onkeydown={onKey} onkeydowncapture={() => { keyboard = true; messages.action(); }}
  onpointerdowncapture={() => { keyboard = false; messages.action(); }} />

<TitleBar onSettings={() => ipc.openSettings()} />
<div class="window">
  <Sidebar {mode} onMode={chooseMode} preset={settings?.preset ?? null} {presets} onPreset={choosePreset}
    {view} onHistory={() => { view = view === "history" ? "queue" : "history"; refreshHistory(); }}
    onWatch={() => { view = view === "watch" ? "queue" : "watch"; refreshWatch(); }} watchBadge={activeRules} />
  <div class="main">
    <!-- A toolbar per view (UI-06). -->
    {#if view === "history"}
      <HistoryToolbar text={historyText} filter={historyFilter} files={batches.reduce((n, b) => n + b.items.length, 0)}
        onSearch={(t) => { historyText = t; refreshHistory(); }}
        onFilter={(f) => { historyFilter = f; refreshHistory(); }} />
    {:else if view === "watch"}
      <WatchToolbar summary={summary(rules)} notificationsOff={notifications === "off" && rules.length > 0}
        onNew={newRule} onOpenNotifications={() => ipc.openNotificationSettings()} />
    {:else}
      <Toolbar {control} {targets} empty={rows.length === 0} primary={start} {total}
        onAdd={pick} onPick={pickTarget} onQuality={setQuality} onStart={() => ipc.start()} />
    {/if}
    {#if view === "watch"}
      <WatchView views={rules} {presets} onFocusRule={(id) => (focusedRule = id)} startAtLogin={settings?.startAtLogin ?? false} {loginError}
        onEdit={editRule}
        onToggle={async (id, on) => (rules = await ipc.toggleRule(id, on))}
        onCopy={(id) => ipc.copyCommand(id).then((ok) => { if (ok) messages.show({ kind: "confirmation", text: "Command copied" }); })}
        onScan={scanRule}
        onRemove={async (id) => (rules = await ipc.removeRule(id))}
        onOpenPrivacy={() => ipc.openPrivacySettings()}
        onChooseFolder={(id) => editRule(id, true)}
        onShowFailure={(name) => { historyText = name; historyFilter = "all"; focusBatch = null; view = "history"; refreshHistory(); }}
        onStartAtLogin={startAtLogin} />
    {:else if view === "history"}
      <HistoryView {batches} text={historyText} filter={historyFilter} {report} focus={focusBatch}
        onUndo={(id) => undo(id)} onReveal={(p) => reveal(ipc.revealPath(p))}
        onRetry={async (b, i) => { const r = await ipc.retryItem(b, i); r.forEach(upsert); if (r.length) view = "queue"; }}
        onClear={async () => { await ipc.clearHistory(); report = null; refreshHistory(); }}
        onDismissReport={() => (report = null)} />
    {:else if rows.length === 0}
      <div class="queue">
        {#if intro}
          {@const card = intro === "first-run" ? "firstRun" : "wheelTip"}
          <IntroCard variant={intro}
            onTurnOn={async () => { answered = true; settings = await ipc.setWheel(true); settings = await ipc.dismissCard(card); }}
            onNotNow={() => { answered = true; ipc.dismissCard(card).then((s) => (settings = s)); }} />
        {/if}
        <EmptyState {mode} onAdd={pick} onInstallHelp={() => ipc.openHelp("install")} />
      </div>
    {:else}
      <!-- A click on the queue's empty space clears the selection, so the
           Output menu acts on every row again (spec D1). -->
      <!-- A grid, not a listbox: rows hold buttons, which an option can't.
           It keeps focus and points at the active row, so VoiceOver reads
           each row the arrow keys reach. -->
      <QueueBar {filter} showFilter={rows.length > FILTER_FROM || filter !== ""} {canClear} {canCancel}
        onFilter={(t) => (filter = t)} onClear={clearFinished} onCancelAll={cancelAll} />
      <div class="queue" role="grid" aria-label="Queue" aria-multiselectable="true" tabindex="0" bind:this={grid}
        aria-activedescendant={anchor !== null && rows.some((r) => r.id === anchor) ? `row-${anchor}` : undefined}
        onclick={(e) => { if (e.target === e.currentTarget) { selected = []; anchor = null; } }}
        onfocusin={() => (gridFocus = true)} onfocusout={() => (gridFocus = false)}
        onkeydown={() => {}}>
        {#each visible as row (row.id)}
          {#if row.op === "merge" && row.inputs.length > 0}
            <CombineRow {row} selected={selected.includes(row.id)} active={anchor === row.id} focused={ringOn(row.id)} appear={fresh(row.id)}
              onSelect={(id, e) => select(id, e.shiftKey ? "range" : e.metaKey ? "toggle" : "replace")}
              onCancel={(id) => ipc.cancelRow(id)} onRetry={(id) => ipc.retryRow(id)} onReveal={(id) => reveal(ipc.revealRow(id))}
              onFix={fix} onRemove={(id) => remove([id])} onReorder={reorder} onRemoveInput={removeInput} />
          {:else}
            <QueueRow {row} selected={selected.includes(row.id)} active={anchor === row.id} focused={ringOn(row.id)} appear={fresh(row.id)}
              onSelect={(id, e) => select(id, e.shiftKey ? "range" : e.metaKey ? "toggle" : "replace")}
              onCancel={(id) => ipc.cancelRow(id)} onRetry={(id) => ipc.retryRow(id)} onReveal={(id) => reveal(ipc.revealRow(id))}
              onFix={fix} onRemove={(id) => remove([id])} />
          {/if}
        {/each}
      </div>
    {/if}
    <StatusBar {rows} message={messages.current} onDismiss={() => messages.dismiss()} output={settings?.outputLabel ?? "beside original"} onOutput={() => ipc.openSettings()}
      undoable={lastUndoable} onUndoLast={() => undo(null)} />
  </div>
</div>
{#if editor}
  <RuleEditor draft={editor.draft} isNew={editor.isNew}
    onCopyCommand={(line) => ipc.copyText(line)} askFolder={editor.askFolder ?? false} targets={watchTargets} {presets}
    onDraft={(r) => ipc.ruleDraft(r)} onDefaults={(t) => ipc.watchPatterns(t)}
    onChoose={() => ipc.pickWatchFolder()} onSave={saveRule} onCancel={() => (editor = null)} />
{/if}
<ConfirmQuit open={confirmQuit} running={rows.filter((r) => r.state === "running").length} rules={quitRules} onCancel={() => (confirmQuit = false)} onQuit={() => ipc.quitNow()} />

<style>
  .window { height: calc(100vh - var(--titlebar)); display: flex; }
  .main { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .queue { flex: 1; overflow-y: auto; container: queue / inline-size; }
  /* The active row draws the ring; with none yet, the grid does. */
  .queue:focus { outline: none; }
  .queue:focus-visible:not([aria-activedescendant]) { outline: 2px solid var(--focus-ring); outline-offset: -2px; }
</style>
