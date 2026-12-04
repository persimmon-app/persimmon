// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, within } from "@testing-library/svelte";
import RuleCard from "./RuleCard.svelte";
import { view } from "../test/fixtures";

HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };

const handlers = () => ({ onOpenPrivacy: vi.fn(), onChooseFolder: vi.fn(), onShowFailure: vi.fn(), onExpand: vi.fn(), onToggle: vi.fn(), onCopy: vi.fn(), onEdit: vi.fn(), onScan: vi.fn(), onRemove: vi.fn() });

describe("RuleCard", () => {
  it("collapsed, a card is one line", async () => {
    const h = handlers();
    render(RuleCard, { view: view({ today: 24 }), preset: "Web image", ...h });
    expect(screen.getByText("~/Inbox")).toBeTruthy();
    expect(screen.getByText("*.jpg, *.png → WEBP · Web image · 24 files today")).toBeTruthy();
    expect(screen.getByText("WATCHING")).toBeTruthy();
    const sw = screen.getByRole("switch", { name: "Watch ~/Inbox" });
    expect(sw.getAttribute("aria-checked")).toBe("true");
    expect(sw.textContent).not.toContain("ACTIVE");
    const chevron = screen.getByRole("button", { name: "Show details for ~/Inbox" });
    expect(chevron.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByText(/prsm watch/)).toBeNull();
    expect(screen.queryByRole("button", { name: /Edit|Scan now|Remove/ })).toBeNull();
    await fireEvent.click(sw);
    expect(h.onToggle).toHaveBeenCalledWith("r1", false);
    await fireEvent.click(chevron);
    expect(h.onExpand).toHaveBeenCalledWith(true);
  });

  it("expanded, it shows the command and its actions", () => {
    const v = view();
    render(RuleCard, { view: v, expanded: true, ...handlers() });
    expect(screen.getByRole("button", { name: "Hide details for ~/Inbox" }).getAttribute("aria-expanded")).toBe("true");
    const code = screen.getByText(v.command);
    expect(code.classList.contains("ellipsis")).toBe(true);
    expect(code.getAttribute("title")).toBe(v.command);
    for (const name of [/Edit/, /Scan now/, /Remove/]) expect(screen.getByRole("button", { name })).toBeTruthy();
  });

  it("reads PAUSED when off", () => {
    render(RuleCard, { view: view({ enabled: false }, { state: "paused" }), ...handlers() });
    expect(screen.getByText("PAUSED")).toBeTruthy();
    expect(screen.getByRole("switch").textContent).not.toContain("PAUSED");
  });

  it("shows its command, and copies it", async () => {
    const h = handlers();
    render(RuleCard, { view: view(), expanded: true, ...h });
    expect(screen.getByText(/prsm watch ~\/Inbox --to webp/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: /Copy/ }));
    expect(h.onCopy).toHaveBeenCalledWith("r1");
  });

  it("asks before it removes", async () => {
    const h = handlers();
    render(RuleCard, { view: view(), expanded: true, ...h });
    await fireEvent.click(screen.getByRole("button", { name: /Remove/ }));
    expect(h.onRemove).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Stop watching" }));
    expect(h.onRemove).toHaveBeenCalledWith("r1");
  });

  it("removing a rule asks with a title", async () => {
    render(RuleCard, { view: view(), expanded: true, ...handlers() });
    await fireEvent.click(screen.getByRole("button", { name: /Remove/ }));
    const dialog = screen.getByRole("dialog", { name: "Stop watching ~/Inbox?" });
    expect(dialog.querySelector("h2")?.textContent).toBe("Stop watching ~/Inbox?");
    expect(screen.getByText("Files there stay as they are.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Stop watching" }).classList.contains("destructive")).toBe(true);
  });

  it("a stopped rule's reason and its fix buttons", async () => {
    const shown = (code: string, reason: string) => ({ state: "unreadable", error: { code, file: null, reason, fix: "x" } }) as never;
    let h = handlers();
    const { unmount } = render(RuleCard, { view: view({}, shown("UNSUPPORTED_INPUT", "Persimmon can’t read this folder")), expanded: true, ...h });
    expect(screen.getByText("Persimmon can’t read this folder")).toBeTruthy();
    expect(screen.queryByText("x")).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Open Privacy & Security" }));
    expect(h.onOpenPrivacy).toHaveBeenCalled();
    expect(screen.queryByRole("button", { name: "Choose another folder…" })).toBeNull();
    unmount();

    h = handlers();
    const second = render(RuleCard, { view: view({}, shown("INTERNAL", "Couldn’t watch this folder: too many open files")), expanded: true, ...h });
    expect(screen.getByText("Couldn’t watch this folder: too many open files")).toBeTruthy();
    const fixes = screen.getByRole("group", { name: "Fix ~/Inbox" });
    await fireEvent.click(within(fixes).getByRole("button", { name: "Scan now" }));
    expect(h.onScan).toHaveBeenCalledWith("r1");
    await fireEvent.click(screen.getByRole("button", { name: "Choose another folder…" }));
    expect(h.onChooseFolder).toHaveBeenCalledWith("r1");
    second.unmount();

    h = handlers();
    render(RuleCard, { view: view({}, { state: "missing" }), expanded: true, ...h });
    expect(screen.getByText("Folder not found — waiting for it")).toBeTruthy();
    expect(screen.queryByRole("group", { name: "Fix ~/Inbox" })).toBeNull();
  });

  it("names the last failure, with a way to it, and any note", async () => {
    const h = handlers();
    const at = new Date(2026, 11, 3, 14, 2).getTime() / 1000;
    render(RuleCard, { view: view({}, { lastFailed: { name: "scan-0231.jpg", reason: "it’s damaged", at }, note: "Couldn't read what this rule had converted, so files already here were left alone" }), expanded: true, ...h });
    expect(screen.getByText("Last failed at 14:02: scan-0231.jpg — it’s damaged")).toBeTruthy();
    expect(screen.getByText(/files already here were left alone/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Show in History" }));
    expect(h.onShowFailure).toHaveBeenCalledWith("scan-0231.jpg");
  });

  it("edits and scans", async () => {
    const h = handlers();
    render(RuleCard, { view: view(), expanded: true, ...h });
    await fireEvent.click(screen.getByRole("button", { name: /Edit/ }));
    await fireEvent.click(screen.getByRole("button", { name: /Scan now/ }));
    expect(h.onEdit).toHaveBeenCalledWith("r1");
    expect(h.onScan).toHaveBeenCalledWith("r1");
  });

  it("a paused rule can't be scanned", () => {
    render(RuleCard, { view: view({ enabled: false }, { state: "paused" }), expanded: true, ...handlers() });
    const scan = screen.getByRole("button", { name: /Scan now/ }) as HTMLButtonElement;
    expect(scan.disabled).toBe(true);
    expect(scan.title).toBe("Turn the rule on to scan");
  });
});
