# Licensing

Sapiens is offered under two licences. You choose the one that fits what you are building.

> This page explains the licences in plain words to help you choose. It is not legal advice, and where it differs from the licence texts, the licence texts decide.

## 1. Open source: AGPL-3.0

Sapiens is free software under the [GNU Affero General Public License, version 3](LICENSE) (`AGPL-3.0-only`).

You may, without asking and without paying:

- use Sapiens, for any purpose, including commercially;
- read, change and port it, including to other operating systems;
- build your own product or service on it.

In return, the licence asks one thing in several forms: **what you build on Sapiens stays open on the same terms.**

- If you give your product to anyone, they must be able to get its complete source under the AGPL.
- If you run a changed version as a network service, the people who use that service must be able to get its source too.
- You keep the copyright notices and the licence.

This covers the whole repository: the core, the adapters and the apps.

## 2. Commercial licence

If you want to put Sapiens inside a product you do not publish under the AGPL (a closed-source app, a hosted service with private changes, an SDK you license to others), you need a commercial licence instead. It replaces the AGPL's conditions with ordinary commercial terms.

To ask about one, contact the maintainers.

<!-- BEFORE PUBLISHING: replace the line above with the address commercial enquiries should go to. -->

## Which one do I need?

| You want to… | Licence |
|---|---|
| Run Sapiens as it is, in your own hiring process | AGPL: nothing more to do |
| Change it for your own internal use, and not give it to anyone or host it for others | AGPL: nothing more to do |
| Port it, improve it, and publish your work under the AGPL | AGPL |
| Offer a hosted service built on a changed Sapiens, and publish those changes | AGPL |
| Ship it inside a closed-source product, or host it with changes you keep private | Commercial |

## Contributions

So that Sapiens can go on being offered under both licences, contributors are asked to sign a contributor agreement before their first change is merged. It lets the project license your contribution under the AGPL and under commercial terms; you keep the copyright to your work. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Third-party code

The core depends on [serde](https://serde.rs) and `serde_json`, which are available under the MIT and Apache 2.0 licences. Every third-party dependency is on a reviewed list that a test enforces: see [Conventions](docs/conventions.md).
