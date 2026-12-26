// SPDX-License-Identifier: GPL-2.0-or-later
// The dialog in which the player types an answer for the game.

import { t } from './texts.js';
import { isIos } from './device.js';
import { h, button, dialog } from './dom.js';

/** The engine's own limit, which means that the script set none. */
const NO_LIMIT = 1000;
/** Pixels of height below which the dialog gets smaller. */
const SHORT = 300;

/** ASCII and half-width kana count 1 and all others 2, unless all become full-width. */
function length(text, isWide) {
  let sum = 0;
  for (const letter of text) sum += !isWide && /^[\0-\x7f\uff61-\uff9f]$/.test(letter) ? 1 : 2;
  return sum;
}

/** Asks `question` of the state. `onAnswer` gets the text, once. Call `close` to take it away. */
export function askDialog({ text, value, maxLength, isWide, isNumber }, onAnswer) {
  let isOver = false;
  const hasLimit = maxLength < NO_LIMIT;
  const counter = hasLimit && h('p', { class: 'counter', id: 'ask-counter' });
  const field = h('input', {
    type: 'text', class: 'field', autocomplete: 'off', autocorrect: 'off', autocapitalize: 'off',
    spellcheck: 'false', enterkeyhint: 'done',
    // No number pad of iPhones has a minus.
    inputmode: isNumber && !isIos ? 'decimal' : null,
    'aria-label': text || null, 'aria-describedby': hasLimit ? 'ask-counter' : null,
  });
  field.value = value;
  const isTooLong = () => hasLimit && length(field.value, isWide) > maxLength;

  function send() {
    if (isOver || isTooLong()) return;
    close();
    onAnswer(field.value);
  }

  const ok = button(t('ok'), send);

  function check() {
    const long = isTooLong();
    ok.disabled = long;
    field.setAttribute('aria-invalid', String(long));
    if (!counter) return;
    counter.textContent = `${length(field.value, isWide)} / ${maxLength}`;
    counter.classList.toggle('error', long);
  }

  field.addEventListener('input', check);
  field.addEventListener('keydown', (event) => {
    // Enter can also end the work of an input method. Safari says so only with the code.
    if (event.key !== 'Enter' || event.isComposing || event.keyCode === 229) return;
    event.preventDefault();
    // A key that was held down in the game must not answer at once.
    if (!event.repeat) send();
  });

  const node = dialog({
    title: text,
    className: 'ask',
    isRequired: true,
    content: [field, counter],
    actions: [ok],
  });

  // Phones do not make the page smaller for the keyboard; it only covers it.
  const seen = window.visualViewport;
  function place() {
    node.style.setProperty('--seen-top', `${seen.offsetTop}px`);
    node.style.setProperty('--seen-height', `${seen.height}px`);
    node.classList.toggle('short', seen.height < SHORT);
  }
  seen?.addEventListener('resize', place);
  seen?.addEventListener('scroll', place);
  if (seen) place();

  function close() {
    if (isOver) return;
    isOver = true;
    seen?.removeEventListener('resize', place);
    seen?.removeEventListener('scroll', place);
    node.close();
  }

  // Something else closed it, for example a browser's way to get out of dialogs.
  node.addEventListener('close', () => {
    if (isOver) return;
    document.body.append(node);
    node.showModal();
    field.focus();
  });

  check();
  field.focus();
  field.setSelectionRange(value.length, value.length);
  return { close };
}
