# Security

Pitwall instances store email addresses and passwords, so please report a vulnerability privately first.

## Report a vulnerability

Do not open a public issue, pull request or discussion with the details. Use GitHub's private vulnerability reporting instead: [report a vulnerability](https://github.com/ET026/pitwall/security/advisories/new). You need a GitHub account, and only you and the maintainer can see the report.

If that form is not available, open an issue that only asks for a private way to get in touch, without any details.

It helps to include:

- what an attacker can do, and what they need for it (an account, league admin rights, access to the network);
- the steps to reproduce it;
- the commit you tested (`git rev-parse HEAD`).

Test only on your own instance, never on someone else's. Leave real passwords, keys and personal data out of the report.

## Which versions get fixes

There are no releases yet. Fixes go to the latest `master` only, not to older commits. To get them, follow the upgrade steps in the [README](README.md#run-your-own-pitwall).

## When to expect an answer

One person maintains Pitwall in their spare time. Expect a first reply within two weeks. If you have heard nothing by then, add a comment to your report as a reminder.

There is no fixed deadline for a fix, because that depends on the problem. You will hear whether the report is accepted. Please keep the details private until a fix is on `master`. After that, a security advisory is published, with credit to you if you want it.

There is no bug bounty.

## Vulnerabilities in dependencies

CI already checks dependencies for known vulnerabilities. If Pitwall is affected by one in a way that others can exploit, report it here privately. Report a new vulnerability in a dependency to that project.
