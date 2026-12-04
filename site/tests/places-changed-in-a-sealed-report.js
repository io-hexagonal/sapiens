// SPDX-License-Identifier: AGPL-3.0-only
export const BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END = 400;
const BYTES_BETWEEN_THE_ONES_CHANGED_IN_THE_MIDDLE = 61;

export function placesChangedInASealedReportOf(byteCount) {
  const isNearAnEnd = (index) => index < BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END || index >= byteCount - BYTES_CHANGED_ONE_BY_ONE_AT_EACH_END;
  return Array.from({ length: byteCount }, (_, index) => index).filter((index) => isNearAnEnd(index) || index % BYTES_BETWEEN_THE_ONES_CHANGED_IN_THE_MIDDLE === 0);
}
