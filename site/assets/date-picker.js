// SPDX-License-Identifier: AGPL-3.0-only
import { areInTheSameMonth, dayOf, dayOfTheMonth, daysLater, daysOfItsWeek, firstDayOfItsWeek, firstWeekdayOf, lastDayOfItsWeek, monthsLater, noonOn, weeksOfItsMonth } from "./days.js";
import { partsOf, whenFocusLeaves, whenPressedOutside } from "./dom.js";
import { dayInWords, monthInWords, weekdayName } from "./local-time.js";

const DAYS_IN_A_WEEK = 7;

const DAY_EACH_KEY_MOVES_TO = {
  ArrowLeft: (day) => daysLater(day, -1),
  ArrowRight: (day) => daysLater(day, 1),
  ArrowUp: (day) => daysLater(day, -DAYS_IN_A_WEEK),
  ArrowDown: (day) => daysLater(day, DAYS_IN_A_WEEK),
  PageUp: (day) => monthsLater(day, -1),
  PageDown: (day) => monthsLater(day, 1),
  Home: firstDayOfItsWeek,
  End: lastDayOfItsWeek,
};

export function startDatePicker(picker) {
  const { field, words, answer, popover, month, earlier, later, weekdays, weeks } = partsOf(picker);
  const firstWeekday = firstWeekdayOf(new Intl.DateTimeFormat().resolvedOptions().locale);
  let today = dayOf(new Date());
  let chosenDay = null;
  let dayInFocus = today;

  weekdays.replaceChildren(...daysOfItsWeek(today, firstWeekday).map(weekdayHeading));

  field.addEventListener("click", () => (popover.hidden ? open() : close()));
  field.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      open();
    }
  });
  earlier.addEventListener("click", () => turnMonths(-1));
  later.addEventListener("click", () => turnMonths(1));
  weeks.addEventListener("click", (event) => {
    const dayButton = event.target.closest("[data-day]");
    if (dayButton !== null) {
      choose(dayButton.dataset.day);
    }
  });
  weeks.addEventListener("keydown", (event) => {
    const dayTheKeyMovesTo = DAY_EACH_KEY_MOVES_TO[event.key];
    if (dayTheKeyMovesTo !== undefined) {
      event.preventDefault();
      showMonthOf(dayTheKeyMovesTo(dayInFocus, firstWeekday));
      focusTheDayInFocus();
    }
  });
  popover.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      event.stopPropagation();
      closeAndReturnToTheField();
    }
  });
  whenPressedOutside(picker, close);
  whenFocusLeaves(picker, close);

  function open() {
    today = dayOf(new Date());
    showMonthOf(chosenDay ?? today);
    popover.hidden = false;
    field.setAttribute("aria-expanded", "true");
    focusTheDayInFocus();
  }

  function close() {
    popover.hidden = true;
    field.setAttribute("aria-expanded", "false");
  }

  function closeAndReturnToTheField() {
    close();
    field.focus();
  }

  function choose(day) {
    chosenDay = day;
    answer.value = day;
    words.textContent = dayInWords(noonOn(day));
    words.classList.remove("unanswered");
    closeAndReturnToTheField();
  }

  function turnMonths(count) {
    if (count < 0 && areInTheSameMonth(dayInFocus, today)) {
      return;
    }
    showMonthOf(monthsLater(dayInFocus, count));
  }

  function showMonthOf(day) {
    dayInFocus = day < today ? today : day;
    month.textContent = monthInWords(noonOn(dayInFocus));
    earlier.setAttribute("aria-disabled", String(areInTheSameMonth(dayInFocus, today)));
    weeks.replaceChildren(...weeksOfItsMonth(dayInFocus, firstWeekday).map(weekRow));
  }

  function focusTheDayInFocus() {
    weeks.querySelector(`[data-day="${dayInFocus}"]`).focus();
  }

  function weekRow(daysOfTheWeek) {
    const row = document.createElement("tr");
    row.append(...daysOfTheWeek.map(dayCell));
    return row;
  }

  function dayCell(day) {
    const cell = document.createElement("td");
    if (day === null) {
      return cell;
    }
    const dayButton = document.createElement("button");
    dayButton.type = "button";
    dayButton.className = "day";
    dayButton.dataset.day = day;
    dayButton.textContent = dayOfTheMonth(day);
    dayButton.setAttribute("aria-label", dayInWords(noonOn(day)));
    dayButton.tabIndex = day === dayInFocus ? 0 : -1;
    dayButton.disabled = day < today;
    if (day === today) {
      dayButton.setAttribute("aria-current", "date");
    }
    cell.setAttribute("aria-selected", String(day === chosenDay));
    cell.append(dayButton);
    return cell;
  }
}

function weekdayHeading(day) {
  const heading = document.createElement("th");
  heading.scope = "col";
  heading.abbr = weekdayName(noonOn(day), "long");
  heading.textContent = weekdayName(noonOn(day), "short");
  return heading;
}
