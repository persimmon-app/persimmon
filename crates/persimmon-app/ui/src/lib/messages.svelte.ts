// SPDX-License-Identifier: GPL-3.0-or-later
// The status bar's one message slot (spec D4, DD-68, the Messages artboard):
// a confirmation or a note clears after six seconds or at the next action in
// the window; a warning stays until it's dismissed or its cause is gone. The
// newest message wins.

export type MessageKind = "confirmation" | "note" | "warning";

export interface Message {
  kind: MessageKind;
  text: string;
  /** What a warning is about, so it can go once that's resolved. */
  cause?: string;
}

export const LIFETIME_MS = 6000;

export class MessageSlot {
  current: Message | null = $state(null);
  #timer: ReturnType<typeof setTimeout> | null = null;

  show(m: Message): void {
    this.#stop();
    this.current = m;
    if (m.kind !== "warning") this.#timer = setTimeout(() => this.#clear(), LIFETIME_MS);
  }

  dismiss(): void {
    this.#clear();
  }

  /** The next action in the window: a confirmation or a note goes. */
  action(): void {
    if (this.current && this.current.kind !== "warning") this.#clear();
  }

  /** A warning's cause is resolved. */
  gone(cause: string): void {
    if (this.current?.kind === "warning" && this.current.cause === cause) this.#clear();
  }

  #clear(): void {
    this.#stop();
    this.current = null;
  }

  #stop(): void {
    if (this.#timer !== null) clearTimeout(this.#timer);
    this.#timer = null;
  }
}
