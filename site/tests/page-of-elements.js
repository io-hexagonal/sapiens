// SPDX-License-Identifier: AGPL-3.0-only
const ATTRIBUTES_IN_THE_ORDER_THE_PAGES_WRITE_THEM = ["class", "role", "aria-label", "src", "alt", "title"];
const PROPERTY_OF_ATTRIBUTE = { class: "className", src: "src", alt: "alt", title: "title" };
const ELEMENTS_WITH_NO_END_TAG = ["img"];

export const pageOfElements = Object.freeze({
  createElement(tagName) {
    const attributes = new Map();
    return {
      tagName,
      children: [],
      textContent: "",
      append(...children) {
        this.children.push(...children);
      },
      setAttribute(name, value) {
        attributes.set(name, value);
      },
      valueOf(attribute) {
        return attributes.get(attribute) ?? this[PROPERTY_OF_ATTRIBUTE[attribute]];
      },
    };
  },
});

export function markupOf(element, addressOfTheSite) {
  const attributes = ATTRIBUTES_IN_THE_ORDER_THE_PAGES_WRITE_THEM.filter((attribute) => element.valueOf(attribute) !== undefined)
    .map((attribute) => ` ${attribute}="${element.valueOf(attribute).replace(addressOfTheSite, "")}"`)
    .join("");
  const start = `<${element.tagName}${attributes}>`;
  if (ELEMENTS_WITH_NO_END_TAG.includes(element.tagName)) {
    return start;
  }
  const inside = element.children.length > 0 ? element.children.map((child) => markupOf(child, addressOfTheSite)).join("") : element.textContent;
  return `${start}${inside}</${element.tagName}>`;
}
