# Security Policy

## Supported Versions

Slint Designer is currently under active pre-1.0 development (`0.1.0`). Security fixes are applied directly to the latest commit on the default branch.

| Version | Supported |
| --- | --- |
| `0.1.x` (latest `main`) | Yes |
| Older commits | No |

## Reporting a Vulnerability

If you discover a security vulnerability (such as unsafe handling of untrusted `.slint` files, path traversal in resource scanning, or command/process execution issues in `--run-preview`), please **do not** open a public GitHub issue with exploit details.

Instead:
1. Contact the repository maintainer privately via GitHub (or use GitHub's **Private vulnerability reporting** if enabled on the repository).
2. Include a clear description of the issue, steps to reproduce, and potential impact.

## Response Process

- We aim to acknowledge vulnerability reports within **72 hours**.
- Confirmed issues will be investigated, patched on `main`, and documented once a fix is available.
- Please allow reasonable time for a fix before disclosing details publicly.
