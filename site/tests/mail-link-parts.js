// SPDX-License-Identifier: AGPL-3.0-only
export function partsOfMailLink(mailLink) {
  const address = new URL(mailLink);
  return { protocol: address.protocol, recipient: address.pathname, subject: address.searchParams.get("subject"), body: address.searchParams.get("body") };
}
