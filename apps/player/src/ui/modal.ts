// SPDX-License-Identifier: GPL-3.0-or-later

// A small modal dialog for the player's screens (the viewer's help, cloud #332): a titled panel over a dimmed page that
// keeps keyboard focus inside it (Tab and Shift+Tab wrap), closes on Esc, its close button or a click outside it, and
// gives focus back to what opened it. The record dialog has its own (record/dialog.ts); this one follows the same
// rules.

import { h, icon } from '../dom';

export interface Modal {
  readonly el: HTMLElement;
  readonly open: boolean;
  /** Opens the modal; focus returns to `opener` (else the element focused now) when it closes. */
  show(opener?: HTMLElement | null): void;
  close(): void;
  dispose(): void;
}

export interface ModalOptions {
  /** The heading, also the dialog's accessible name. */
  title: string;
  /** For the dialog's id and its heading's id. */
  id: string;
  /** The content, rebuilt each time the modal opens. */
  body(): HTMLElement;
  /** The panel's extra class. */
  className?: string;
}

const FOCUSABLE = 'button, input, select, textarea, a[href], summary, [tabindex]:not([tabindex="-1"])';

export function createModal(options: ModalOptions): Modal {
  const titleId = `${options.id}-title`;
  const body = h('div.modal-body');
  const close = h('button.icon-btn.modal-close', { type: 'button', 'aria-label': 'Close' }, icon('close'));
  const panel = h(
    'section.modal',
    { id: options.id, role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': titleId, tabindex: -1, class: options.className },
    h('header.modal-head', {}, h('h2.modal-title', { id: titleId }, options.title), close),
    body,
  );
  const backdrop = h('div.modal-backdrop', { hidden: true }, panel);
  let opener: HTMLElement | null = null;
  const disposers: Array<() => void> = [];

  const focusable = () =>
    [...panel.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((el) => !el.hasAttribute('disabled') && el.getClientRects().length > 0);

  const modal: Modal = {
    el: backdrop,
    get open() {
      return !backdrop.hidden;
    },
    show(from) {
      if (modal.open) return;
      opener = from ?? (document.activeElement instanceof HTMLElement ? document.activeElement : null);
      body.replaceChildren(options.body());
      backdrop.hidden = false;
      body.scrollTop = 0;
      panel.focus({ preventScroll: true });
    },
    close() {
      if (!modal.open) return;
      backdrop.hidden = true;
      const back = opener;
      opener = null;
      if (back?.isConnected) back.focus({ preventScroll: true });
    },
    dispose() {
      for (const fn of disposers) fn();
      backdrop.remove();
    },
  };

  close.addEventListener('click', () => modal.close());
  // A press outside the panel closes it, if it also ends outside: a drag into or out of the panel does not.
  let downOutside = false;
  let upOutside = false;
  backdrop.addEventListener('pointerdown', (e) => (downOutside = e.target === backdrop));
  backdrop.addEventListener('pointerup', (e) => (upOutside = e.target === backdrop));
  backdrop.addEventListener('click', (e) => {
    if (downOutside && upOutside && e.target === backdrop) modal.close();
    downOutside = upOutside = false;
  });
  panel.addEventListener('keydown', (e) => {
    // No key reaches the page behind: not the viewer's Esc, not Alt+R (Record), not Gource's keys.
    e.stopPropagation();
    if (e.key === 'Escape') {
      // Not the viewer's Esc too (screens/viewer.ts), nor Gource's.
      e.preventDefault();
      modal.close();
      return;
    }
    if (e.key !== 'Tab') return;
    const items = focusable();
    if (items.length === 0) {
      e.preventDefault();
      return;
    }
    const first = items[0]!;
    const last = items[items.length - 1]!;
    if (e.shiftKey && (document.activeElement === first || document.activeElement === panel)) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  });
  // Focus that leaves by other means (a screen reader's virtual cursor, a script) comes back.
  // Another modal dialog opened over this one (a running recording's progress) keeps its focus.
  const keepFocus = (e: FocusEvent) => {
    if (!modal.open || !(e.target instanceof Element) || panel.contains(e.target)) return;
    if (e.target.closest('[aria-modal="true"]')) return;
    panel.focus({ preventScroll: true });
  };
  document.addEventListener('focusin', keepFocus);
  disposers.push(() => document.removeEventListener('focusin', keepFocus));
  return modal;
}
