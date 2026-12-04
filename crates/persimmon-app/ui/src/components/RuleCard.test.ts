// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import RuleCard from "./RuleCard.svelte";
import { view } from "../test/fixtures";

HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };

const handlers = () => ({ onExpand: vi.fn(), onToggle: vi.fn(), onCopy: vi.fn(), onEdit: vi.fn(), onScan: vi.fn(), onRemove: vi.fn() });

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

  it("says why it can't read its folder, and how to fix it", () => {
    render(RuleCard, {
      view: view({}, { state: "unreadable", error: { code: "UNSUPPORTED_INPUT", file: null, reason: "Persimmon can't read this folder", fix: "Allow Persimmon in System Settings → Privacy & Security → Files and Folders" } } as never),
      expanded: true, ...handlers(),
    });
    expect(screen.getByText("Persimmon can't read this folder")).toBeTruthy();
    expect(screen.getByText("Allow Persimmon in System Settings → Privacy & Security → Files and Folders")).toBeTruthy();
  });

  it("names the last failure and any note", () => {
    render(RuleCard, { view: view({}, { lastFailed: { name: "scan-0231.jpg", reason: "it's damaged" }, note: "Couldn't read what this rule had converted, so files already here were left alone" }), expanded: true, ...handlers() });
    expect(screen.getByText("Last failed: scan-0231.jpg — it's damaged")).toBeTruthy();
    expect(screen.getByText(/files already here were left alone/)).toBeTruthy();
  });

  it("edits and scans", async () => {
    const h = handlers();
    render(RuleCard, { view: view(), expanded: true, ...h });
    await fireEvent.click(screen.getByRole("button", { name: /Edit/ }));
    await fireEvent.click(screen.getByRole("button", { name: /Scan now/ }));
    expect(h.onEdit).toHaveBeenCalledWith("r1");
    expect(h.onScan).toHaveBeenCalledWith("r1");
  });
});
