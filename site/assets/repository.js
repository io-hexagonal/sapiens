// SPDX-License-Identifier: AGPL-3.0-only
const GITHUB_PAGES_HOST = /^([a-z0-9-]+)\.github\.io$/i;
export const FOLDERS_OF_THIS_SITE = ["assets", "details", "invite", "join", "report"];

export function downloadAddressOfPagesSite(address) {
  const repository = repositoryAddressOfPagesSite(address);
  return repository === null ? null : `${repository}/releases/latest/download/Sapiens.zip`;
}

export function repositoryAddressOfPagesSite({ hostname, pathname }) {
  const owner = GITHUB_PAGES_HOST.exec(hostname)?.[1];
  const firstFolder = pathname.split("/").filter(Boolean)[0];
  if (owner === undefined || firstFolder === undefined || FOLDERS_OF_THIS_SITE.includes(firstFolder) || firstFolder.includes(".")) {
    return null;
  }
  return `https://github.com/${owner}/${firstFolder}`;
}
