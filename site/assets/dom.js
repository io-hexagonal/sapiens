// SPDX-License-Identifier: AGPL-3.0-only
export function fillSlots(root, textBySlot) {
  for (const [slot, text] of Object.entries(textBySlot)) {
    for (const element of root.querySelectorAll(`[data-slot="${slot}"]`)) {
      element.textContent = text;
    }
  }
}

export function fillWithEmphasis(element, parts) {
  element.replaceChildren(...parts.map((part) => (part.isEmphasised ? strongText(part.text) : document.createTextNode(part.text))));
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

export function showImageOrHide(image, source) {
  if (source === null) {
    image.removeAttribute("src");
    image.hidden = true;
  } else {
    image.src = source;
    image.hidden = false;
  }
}

export function show(element) {
  element.hidden = false;
}

export function hide(element) {
  element.hidden = true;
}

export function whenPressedOutside(element, respond) {
  document.addEventListener("pointerdown", (event) => {
    if (!element.contains(event.target)) {
      respond();
    }
  });
}

export function whenFocusLeaves(element, respond) {
  element.addEventListener("focusout", (event) => {
    if (event.relatedTarget !== null && !element.contains(event.relatedTarget)) {
      respond();
    }
  });
}

export function partsOf(root) {
  return Object.fromEntries(Array.from(root.querySelectorAll("[data-part]"), (part) => [part.dataset.part, part]));
}

function strongText(text) {
  const strong = document.createElement("strong");
  strong.textContent = text;
  return strong;
}
