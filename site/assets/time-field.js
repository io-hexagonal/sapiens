// SPDX-License-Identifier: AGPL-3.0-only
import { partsOf, whenFocusLeaves, whenPressedOutside } from "./dom.js";
import { lastTimeNotAfter, timeOfDayFromTyping, timesOfDayEvery } from "./time-of-day.js";

const MINUTES_BETWEEN_TIMES_OFFERED = 15;
const TIME_THE_LIST_OPENS_AT_WHEN_NONE_IS_TYPED = "09:00";
const STEPS_EACH_KEY_MOVES = { ArrowUp: -1, ArrowDown: 1 };

export function startTimeField(timeField) {
  const { field, list } = partsOf(timeField);
  const timesOffered = timesOfDayEvery(MINUTES_BETWEEN_TIMES_OFFERED);
  const options = timesOffered.map(optionFor);
  let optionInFocus = null;

  list.replaceChildren(...options);

  field.addEventListener("click", open);
  field.addEventListener("input", open);
  field.addEventListener("change", keepWhatWasTypedAsATimeOfDay);
  field.addEventListener("keydown", (event) => {
    if (event.key in STEPS_EACH_KEY_MOVES) {
      event.preventDefault();
      moveFocusInTheList(STEPS_EACH_KEY_MOVES[event.key]);
    } else if (event.key === "Enter") {
      chooseOnEnter(event);
    } else if (event.key === "Tab") {
      close();
    } else if (event.key === "Escape" && !list.hidden) {
      event.stopPropagation();
      close();
    }
  });
  list.addEventListener("pointerdown", (event) => event.preventDefault());
  list.addEventListener("click", (event) => {
    const option = event.target.closest("[role=option]");
    if (option !== null) {
      choose(option.textContent);
    }
  });
  whenPressedOutside(timeField, close);
  whenFocusLeaves(timeField, close);

  function open() {
    const timeTyped = timeOfDayFromTyping(field.value);
    for (const option of options) {
      option.setAttribute("aria-selected", String(option.textContent === timeTyped));
    }
    list.hidden = false;
    field.setAttribute("aria-expanded", "true");
    putFocusInTheListOn(null);
    bringIntoView(optionNearestToWhatWasTyped());
  }

  function close() {
    list.hidden = true;
    field.setAttribute("aria-expanded", "false");
    putFocusInTheListOn(null);
  }

  function choose(time) {
    field.value = time;
    close();
  }

  function chooseOnEnter(event) {
    if (!list.hidden) {
      event.preventDefault();
    }
    if (optionInFocus === null) {
      keepWhatWasTypedAsATimeOfDay();
      close();
    } else {
      choose(optionInFocus.textContent);
    }
  }

  function keepWhatWasTypedAsATimeOfDay() {
    field.value = timeOfDayFromTyping(field.value) ?? field.value;
  }

  function moveFocusInTheList(steps) {
    if (list.hidden) {
      open();
      putFocusInTheListOn(optionNearestToWhatWasTyped());
      return;
    }
    const from = options.indexOf(optionInFocus ?? optionNearestToWhatWasTyped());
    const to = optionInFocus === null ? from : Math.min(Math.max(from + steps, 0), options.length - 1);
    putFocusInTheListOn(options[to]);
  }

  function putFocusInTheListOn(option) {
    optionInFocus?.classList.remove("is-in-focus");
    optionInFocus = option;
    if (option === null) {
      field.removeAttribute("aria-activedescendant");
      return;
    }
    option.classList.add("is-in-focus");
    field.setAttribute("aria-activedescendant", option.id);
    bringIntoView(option);
  }

  function optionNearestToWhatWasTyped() {
    const timeWanted = timeOfDayFromTyping(field.value) ?? TIME_THE_LIST_OPENS_AT_WHEN_NONE_IS_TYPED;
    return options[timesOffered.indexOf(lastTimeNotAfter(timeWanted, timesOffered))];
  }

  function bringIntoView(option) {
    const isAbove = option.offsetTop < list.scrollTop;
    const isBelow = option.offsetTop + option.offsetHeight > list.scrollTop + list.clientHeight;
    if (isAbove || isBelow) {
      list.scrollTop = option.offsetTop - (list.clientHeight - option.offsetHeight) / 2;
    }
  }

  function optionFor(time) {
    const option = document.createElement("li");
    option.id = `${list.id}-${time.replace(":", "")}`;
    option.setAttribute("role", "option");
    option.setAttribute("aria-selected", "false");
    option.textContent = time;
    return option;
  }
}
