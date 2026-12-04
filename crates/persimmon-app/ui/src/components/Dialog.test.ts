// SPDX-License-Identifier: GPL-3.0-or-later
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";
import Dialog from "./Dialog.svelte";

// jsdom has no modal dialogs.
HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) { this.open = true; };
HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) { this.open = false; };

const props = (over = {}) => ({
  open: true, title: "Delete Web image?", message: "Rows and rules using it keep their settings.",
  action: "Delete", destructive: true, onCancel: vi.fn(), onAction: vi.fn(), ...over,
});

describe("Dialog", () => {
  it("a dialog has a title and two answers", () => {
    render(Dialog, props());
    const dialog = screen.getByRole("dialog", { name: "Delete Web image?" });
    expect(dialog.querySelector("h2")?.textContent).toBe("Delete Web image?");
    expect(screen.getByText("Rows and rules using it keep their settings.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Cancel" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Delete" }).classList.contains("destructive")).toBe(true);
  });

  it("the action is primary when it isn't destructive", () => {
    render(Dialog, props({ destructive: false, action: "Save" }));
    expect(screen.getByRole("button", { name: "Save" }).classList.contains("primary")).toBe(true);
  });

  it("names its own cancel", () => {
    render(Dialog, props({ cancel: "Keep editing" }));
    expect(screen.getByRole("button", { name: "Keep editing" })).toBeTruthy();
  });

  // jsdom doesn't turn Return into a click: the browser presses the focused
  // button, so the safe answer is the one that holds focus.
  it("Return takes the safe answer and Esc cancels", async () => {
    const opener = document.createElement("button");
    document.body.append(opener);
    opener.focus();
    const p = props({ open: false });
    const { rerender } = render(Dialog, p);
    await rerender({ ...p, open: true });
    const cancel = screen.getByRole("button", { name: "Cancel" });
    expect(document.activeElement).toBe(cancel);
    await fireEvent.keyDown(cancel, { key: "Enter" });
    expect(p.onAction).not.toHaveBeenCalled();
    await fireEvent.click(cancel);
    expect(p.onCancel).toHaveBeenCalledTimes(1);
    await fireEvent(screen.getByRole("dialog"), new Event("cancel", { cancelable: true }));
    expect(p.onCancel).toHaveBeenCalledTimes(2);
    expect(p.onAction).not.toHaveBeenCalled();
    await rerender({ ...p, open: false });
    expect(document.activeElement).toBe(opener);
    opener.remove();
  });
});
