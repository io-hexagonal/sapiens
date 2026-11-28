# Contributing to Sapiens

Thank you for wanting to help. This page says how to get a change accepted with the least friction.

## Before you write code

- **Read [Conventions](docs/conventions.md).** The architecture rules are enforced by tests, so it saves time to know them first.
- **For anything that changes a verdict, start from a scenario.** Describe the situation as a recorded session and say what the verdict should be, then make it pass. See [Scenarios](docs/scenarios.md).
- **For a new operating system, read [Porting to Windows](docs/porting-to-windows.md).** The same steps apply to any system.

## The one rule about verdicts

A wrong accusation of an honest person is the worst thing Sapiens can do. A change that makes the rules catch more must come with scenarios showing which ordinary, honest setups still come out clean. Reviewers will ask "who does this wrongly flag?" before "what does this catch?".

## Checks

One command runs everything a reviewer will run:

```sh
sh scripts/check.sh        # everything, including the macOS app
sh scripts/check.sh core   # the Rust core only: works on any system
```

It must pass. It covers formatting, lints with warnings as errors, the tests in both the debug and the optimised build, the architecture test, and the macOS app's tests.

## What a good change looks like

- It does one thing.
- New behaviour has a test that fails without it.
- The code explains itself through its names and structure. It carries no comments except the three kinds [Conventions](docs/conventions.md#comments) lists.
- Evidence text states only what was observed, in the past tense, with how long it lasted. No wording that reads as proof.
- It adds no third-party dependency without saying why in the pull request. The architecture test holds a reviewed list.

## Contributor agreement

Sapiens is offered under the AGPL and under a commercial licence ([LICENSING.md](LICENSING.md)). To keep that possible, you will be asked to sign a contributor agreement before your first change is merged. You keep the copyright to your work; the agreement lets the project license it under both.

<!-- BEFORE PUBLISHING: link the contributor agreement here once counsel has supplied its text. -->

## Reporting a wrongful flag

If Sapiens flagged something it should not have, that is a bug of the most important kind. Open an issue with what the app was, what the finding and its evidence said, and, if you can, the seconds that led to it written as a [scenario](docs/scenarios.md).

## Security

Please do not open a public issue for a vulnerability. Contact the maintainers privately first.

<!-- BEFORE PUBLISHING: add the address security reports should go to. -->
