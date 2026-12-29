# SigmaOS-SigmaOS-mountpoint

Check whether a directory or file is a mountpoint — a faithful Rust port of
util-linux 2.41.3 `mountpoint(1)`.

## Usage

```
mountpoint [-qd] /path/to/directory
mountpoint -x /dev/device
```

- `-q, --quiet` — suppress output
- `--nofollow` — do not follow symlinks (lstat)
- `-d, --fs-devno` — print `maj:min` of the filesystem
- `-x, --devno` — print `maj:min` of the block device

Exit status: `0` mountpoint / device ok, `32` not a mountpoint (or not a block
device), `1` usage/stat error.

Detection reads `/proc/self/mountinfo` (libmount-style canonicalized target
match, last entry wins) with the traditional `stat(path/..)`` dev/ino
comparison as fallback when mountinfo is unavailable.

## Verification

- `cargo test` — 6 lib + 16 CLI tests
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`
- Differential harness vs `/usr/bin/mountpoint` (util-linux 2.41.3):
  72 invocations byte-identical on stdout+stderr+exit code
