# SigmaOS-uptime

SigmaOS system uptime monitoring tool.

## Overview
Provides system uptime information in human-readable and machine-readable formats.

## Features
- Human-readable uptime format
- JSON output for scripting
- Seconds-only output
- Boot time tracking
- Reads from /proc/uptime

## Usage

```bash
sigmaos-uptime          # Show uptime in human-readable format
sigmaos-uptime --json   # Show uptime in JSON format
sigmaos-uptime --seconds # Show uptime in seconds
```

## Build & Test

```sh
cargo build
cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-thermal-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-thermal-manager) — Thermal management
- [SigmaOS-process-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-process-manager) — Process management
- [SigmaOS-audit-log](https://github.com/AaryanSinghChauhan09/SigmaOS-audit-log) — Audit logging
