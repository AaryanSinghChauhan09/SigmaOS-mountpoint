// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-mountpoint — check whether a path is a mountpoint.
//!
//! Faithful Rust port of util-linux 2.41.3 `sys-utils/mountpoint.c`.
//! Detection uses `/proc/self/mountinfo` (libmount-style target match,
//! last matching entry wins) with the traditional `stat(path/..)`
//! dev/ino comparison as fallback when mountinfo is unavailable.

#![forbid(unsafe_code)]

use std::fs;
use std::path::Path;

/// Exit status for "not a mountpoint" (MOUNTPOINT_EXIT_NOMNT).
pub const EXIT_NOMNT: i32 = 32;

/// `stat(2)` wrapper data needed by the tool.
#[derive(Clone, Copy, Debug)]
pub struct StatInfo {
    pub dev: u64,
    pub ino: u64,
    pub mode: u32,
    pub rdev: u64,
}

/// stat/lstat a path; `nofollow` selects `lstat(2)`.
pub fn stat_path(path: &str, nofollow: bool) -> std::io::Result<StatInfo> {
    let p = Path::new(path);
    let md = if nofollow {
        fs::symlink_metadata(p)?
    } else {
        fs::metadata(p)?
    };
    use std::os::unix::fs::MetadataExt;
    Ok(StatInfo {
        dev: md.dev(),
        ino: md.ino(),
        mode: md.mode() as u32,
        rdev: md.rdev(),
    })
}

pub fn is_dir(mode: u32) -> bool {
    mode & 0o170000 == 0o040000
}

pub fn is_symlink(mode: u32) -> bool {
    mode & 0o170000 == 0o120000
}

pub fn is_block_device(mode: u32) -> bool {
    mode & 0o170000 == 0o060000
}

/// Decode Linux `dev_t` into (major, minor) — glibc `major()`/`minor()`.
pub fn dev_major(dev: u64) -> u32 {
    (((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff)) as u32
}

pub fn dev_minor(dev: u64) -> u32 {
    ((dev & 0xff) | ((dev >> 12) & !0xff)) as u32
}

/// Encode (major, minor) into a Linux `dev_t` — glibc `makedev()`.
pub fn makedev(major: u32, minor: u32) -> u64 {
    let maj = major as u64;
    let min = minor as u64;
    (min & 0xff) | ((maj & 0xfff) << 8) | ((min & !0xff) << 12) | ((maj & !0xfff) << 32)
}

/// Unescape libmount octal escapes (`\040` style) in mountinfo fields.
fn unescape_mountinfo(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 4 <= b.len() {
            let d = &b[i + 1..i + 4];
            if d.iter().all(|c| (b'0'..=b'7').contains(c)) {
                out.push(((d[0] - b'0') << 6) | ((d[1] - b'0') << 3) | (d[2] - b'0'));
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Canonicalize like libmount's `mnt_resolve_path` (realpath semantics).
fn canonicalize(path: &str) -> String {
    fs::canonicalize(path)
        .ok()
        .and_then(|p| p.to_str().map(str::to_owned))
        .unwrap_or_else(|| path.to_string())
}

/// Parse `/proc/self/mountinfo` and return the dev_t of the last entry
/// whose mount point equals the canonicalized `path`.
/// Returns `Ok(None)` when mountinfo is readable but has no match,
/// `Err(())` when the table itself cannot be loaded (fallback applies).
fn mountinfo_devno(path: &str) -> Result<Option<u64>, ()> {
    let data = fs::read_to_string("/proc/self/mountinfo").map_err(|_| ())?;
    let canon = canonicalize(path);
    let mut found: Option<u64> = None;
    for line in data.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        // seq parent maj:min root mountpoint opts... - fstype source super
        if fields.len() < 6 {
            continue;
        }
        let sep = match fields.iter().position(|f| *f == "-") {
            Some(i) => i,
            None => continue,
        };
        if sep < 5 {
            continue;
        }
        let target = unescape_mountinfo(fields[4]);
        if target == canon {
            if let Some((maj, min)) = fields[2].split_once(':') {
                if let (Ok(maj), Ok(min)) = (maj.parse::<u32>(), min.parse::<u32>()) {
                    found = Some(makedev(maj, min));
                }
            }
        }
    }
    Ok(found)
}

/// Traditional fallback: stat `path/..` and compare dev/ino.
/// Returns the device of `path` itself when it looks like a mountpoint.
fn fallback_devno(path: &str, st: &StatInfo) -> Option<u64> {
    let cn = canonicalize(path);
    let parent = format!("{}/..", cn);
    let pst = stat_path(&parent, false).ok()?;
    if st.dev != pst.dev || st.ino == pst.ino {
        Some(st.dev)
    } else {
        None
    }
}

/// `dir_to_device` from mountpoint.c: resolve the filesystem dev_t for
/// `path`, or `None` when it is not a mountpoint.
pub fn dir_to_device(path: &str, st: &StatInfo) -> Option<u64> {
    match mountinfo_devno(path) {
        Ok(Some(dev)) => Some(dev),
        Ok(None) => None,
        Err(()) => fallback_devno(path, st),
    }
}

/// Bare `strerror` text without Rust's `(os error N)` suffix.
pub fn errno_str(err: &std::io::Error) -> String {
    // io::Error Display appends " (os error N)"; recover the bare text.
    let msg = err.to_string();
    if let Some(pos) = msg.rfind(" (os error") {
        msg[..pos].to_string()
    } else {
        msg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_major_minor_roundtrip() {
        for (maj, min) in [(0u32, 40u32), (259, 2), (8, 0), (7, 999), (0, 0)] {
            let d = makedev(maj, min);
            assert_eq!(dev_major(d), maj);
            assert_eq!(dev_minor(d), min);
        }
    }

    #[test]
    fn file_type_predicates() {
        // mode_t layout: S_IFMT 0o170000
        assert!(is_dir(0o040755));
        assert!(!is_dir(0o100644));
        assert!(is_symlink(0o120777));
        assert!(!is_symlink(0o040755));
        assert!(is_block_device(0o060660));
        assert!(!is_block_device(0o100600));
    }

    #[test]
    fn mountinfo_parse_root() {
        let st = stat_path("/", false).unwrap();
        // "/" is always a mountpoint on Linux
        assert!(dir_to_device("/", &st).is_some());
    }

    #[test]
    fn non_mountpoint_dir() {
        let dir = std::env::temp_dir().join(format!("mp-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let st = stat_path(dir.to_str().unwrap(), false).unwrap();
        // temp dir itself is not a mountpoint (unless /tmp is and dir is under it —
        // but the dir itself is not a mount target)
        assert!(dir_to_device(dir.to_str().unwrap(), &st).is_none());
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn stat_missing_fails() {
        assert!(stat_path("/definitely/not/here/xyz", false).is_err());
        assert!(stat_path("/definitely/not/here/xyz", true).is_err());
    }

    #[test]
    fn errno_str_strips_os_error() {
        let e = std::io::Error::from_raw_os_error(2);
        assert_eq!(errno_str(&e), "No such file or directory");
    }
}
