// SPDX-License-Identifier: AGPL-3.0-only
const GITHUB_PAGES_HOST = /^([a-z0-9-]+)\.github\.io$/i;
export const FOLDERS_OF_THIS_SITE = ["assets", "details", "invite", "join", "report"];
export const REPOSITORY_OF_THE_APP = "https://github.com/io-hexagonal/sapiens";
export const NAME_OF_THE_APP_IN_A_RELEASE = "Sapiens.zip";

export function downloadAddressOfTheApp(address) {
  return `${repositoryOfTheAppFor(address)}/releases/latest/download/${NAME_OF_THE_APP_IN_A_RELEASE}`;
}

export function repositoryOfTheAppFor(address) {
  return repositoryAddressOfPagesSite(address) ?? REPOSITORY_OF_THE_APP;
}

export function repositoryAddressOfPagesSite({ hostname, pathname }) {
  const owner = GITHUB_PAGES_HOST.exec(hostname)?.[1];
  const firstFolder = pathname.split("/").filter(Boolean)[0];
  if (owner === undefined || firstFolder === undefined || FOLDERS_OF_THIS_SITE.includes(firstFolder) || firstFolder.includes(".")) {
    return null;
  }
  return `https://github.com/${owner}/${firstFolder}`;
}
