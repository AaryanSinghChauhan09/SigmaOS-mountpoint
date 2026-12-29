# SigmaOS-mountpoint

Check whether a directory or file is a mountpoint: /proc/self/mountinfo target matching (canonicalized, last wins) with stat(path/..) fallback, --nofollow lstat, -d/-x maj:min device numbers, util-linux-faithful getopt diagnostics and exit code 32 (util-linux mountpoint port)

## Overview

`SigmaOS-mountpoint` — Check whether a directory or file is a mountpoint: /proc/self/mountinfo target matching (canonicalized, last wins) with stat(path/..) fallback, --nofollow lstat, -d/-x maj:min device numbers, util-linux-faithful getopt diagnostics and exit code 32 (util-linux mountpoint port). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
