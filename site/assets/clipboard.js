// SPDX-License-Identifier: AGPL-3.0-only
export const WORDS_OF_A_PASTED_LINK = "Open your Sapiens invitation";

const CHARACTER_IN_HTML = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };
const CHARACTER_THAT_HTML_RESERVES = /[&<>"']/g;

export function linkAsHtml(address) {
  return `<a href="${inHtml(address)}">${inHtml(WORDS_OF_A_PASTED_LINK)}</a>`;
}

export async function copyText(text) {
  if (navigator.clipboard?.writeText === undefined) {
    return false;
  }
  return wasAllowed(() => navigator.clipboard.writeText(text));
}

export async function copyLink(address) {
  if (typeof ClipboardItem === "undefined" || navigator.clipboard?.write === undefined) {
    return copyText(address);
  }
  const bothForms = new ClipboardItem({
    "text/html": new Blob([linkAsHtml(address)], { type: "text/html" }),
    "text/plain": new Blob([address], { type: "text/plain" }),
  });
  return wasAllowed(() => navigator.clipboard.write([bothForms]));
}

async function wasAllowed(copy) {
  try {
    await copy();
    return true;
  } catch (refusal) {
    if (refusal instanceof DOMException) {
      return false;
    }
    throw refusal;
  }
}

function inHtml(text) {
  return text.replace(CHARACTER_THAT_HTML_RESERVES, (character) => CHARACTER_IN_HTML[character]);
}
