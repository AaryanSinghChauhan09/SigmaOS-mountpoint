# STATUS — SigmaOS-SigmaOS-mountpoint

- **Status**: Implemented (Beta)
- **Upstream**: util-linux 2.41.3 `sys-utils/mountpoint.c` port
- **Engine**: `/proc/self/mountinfo` target matching (canonicalized, last
  match wins, octal-escape unescape) + `stat(path/..)` fallback;
  `lstat` for `--nofollow`; `st_rdev` decode for `-x`.
- **Oracle parity**: 72/72 differential invocations byte-identical
  (stdout+stderr+rc) vs util-linux 2.41.3, incl. exit code 32 for
  non-mountpoints, `--devno`/`--nofollow` mutual exclusion, getopt
  abbreviation/ambiguity diagnostics, argv[0]-raw getopt errors.
- **Limits**: mountinfo fallback path exercised only when
  `/proc/self/mountinfo` is unreadable (not testable on normal hosts).
