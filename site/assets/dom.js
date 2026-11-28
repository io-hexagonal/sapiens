// SPDX-License-Identifier: AGPL-3.0-only
export function fillSlots(root, textBySlot) {
  for (const [slot, text] of Object.entries(textBySlot)) {
    for (const element of root.querySelectorAll(`[data-slot="${slot}"]`)) {
      element.textContent = text;
    }
  }
}

export function copyOfTemplate(templateId) {
  return document.getElementById(templateId).content.firstElementChild.cloneNode(true);
}

export function listItems(texts) {
  return texts.map((text) => {
    const item = document.createElement("li");
    item.textContent = text;
    return item;
  });
}

export function show(element) {
  element.hidden = false;
}

export function hide(element) {
  element.hidden = true;
}
