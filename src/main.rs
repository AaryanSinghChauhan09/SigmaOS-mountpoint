#![forbid(unsafe_code)]

// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-mountpoint — CLI entry point (util-linux mountpoint.c port).

use sigmaos_mountpoint::*;
use std::env;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use std::sync::OnceLock;

static ARGV0: OnceLock<String> = OnceLock::new();
static PROG: OnceLock<String> = OnceLock::new();

const OPT_NOFOLLOW: u8 = 255;

const LONGOPTS: &[(&str, u8)] = &[
    ("quiet", b'q'),
    ("nofollow", OPT_NOFOLLOW),
    ("fs-devno", b'd'),
    ("devno", b'x'),
    ("help", b'h'),
    ("version", b'V'),
];

fn argv0_raw() -> &'static str {
    ARGV0.get().map(String::as_str).unwrap_or("mountpoint")
}

fn prog() -> &'static str {
    PROG.get().map(String::as_str).unwrap_or("mountpoint")
}

fn out(s: &str) {
    let mut o = std::io::stdout().lock();
    let _ = o.write_all(s.as_bytes());
}

fn err(msg: &str) -> ! {
    eprintln!("{}: {}", prog(), msg);
    exit(1);
}

fn warnx(msg: &str) {
    eprintln!("{}: {}", prog(), msg);
}

fn tryhelp() -> ! {
    eprintln!("Try '{} --help' for more information.", prog());
    exit(1);
}

fn errtryhelp(msg: &str) -> ! {
    eprintln!("{}: {}", argv0_raw(), msg);
    tryhelp();
}

fn usage() -> ! {
    out("\nUsage:\n mountpoint [-qd] /path/to/directory\n mountpoint -x /dev/device\n\nCheck whether a directory or file is a mountpoint.\n\nOptions:\n -q, --quiet        quiet mode - don't print anything\n     --nofollow     do not follow symlink\n -d, --fs-devno     print maj:min device number of the filesystem\n -x, --devno        print maj:min device number of the block device\n\n -h, --help         display this help\n -V, --version      display version\n\nFor more details see mountpoint(1).\n");
    exit(0);
}

fn version() -> ! {
    out("mountpoint from util-linux 2.41.3\n");
    exit(0);
}

/// Resolve a long option name (with unique-prefix abbreviation).
/// Returns (canonical_index, ambiguous_names) — mirrors getopt_long.
fn match_long(name: &str) -> Result<usize, Vec<String>> {
    let matches: Vec<usize> = LONGOPTS
        .iter()
        .enumerate()
        .filter(|(_, (n, _))| n.starts_with(name))
        .map(|(i, _)| i)
        .collect();
    if matches.len() == 1 {
        Ok(matches[0])
    } else if matches.is_empty() {
        Err(vec![])
    } else {
        Err(matches.iter().map(|&i| LONGOPTS[i].0.to_string()).collect())
    }
}

fn main() {
    let args: Vec<Vec<u8>> = env::args_os()
        .map(|a| a.as_os_str().as_bytes().to_vec())
        .collect();
    if !args.is_empty() {
        let _ = ARGV0.set(String::from_utf8_lossy(&args[0]).into_owned());
        let base = args[0]
            .iter()
            .rposition(|&b| b == b'/')
            .map(|i| &args[0][i + 1..])
            .unwrap_or(&args[0]);
        let _ = PROG.set(String::from_utf8_lossy(base).into_owned());
    }

    let mut quiet = false;
    let mut nofollow = false;
    let mut fs_devno = false;
    let mut dev_devno = false;

    // Permuting getopt_long over "qdxhV" + longopts.
    let mut operands: Vec<Vec<u8>> = Vec::new();
    let mut i = 1usize;
    let mut end_opts = false;
    while i < args.len() {
        let a = &args[i];
        if end_opts || a.is_empty() || a[0] != b'-' || a.len() == 1 {
            operands.push(a.clone());
            i += 1;
            continue;
        }
        if a == b"--" {
            end_opts = true;
            i += 1;
            continue;
        }
        if a.starts_with(b"--") {
            let body = &a[2..];
            let (name, has_eq) = match body.iter().position(|&b| b == b'=') {
                Some(p) => (&body[..p], true),
                None => (body, false),
            };
            let name_s = String::from_utf8_lossy(name).into_owned();
            match match_long(&name_s) {
                Ok(idx) => {
                    if has_eq {
                        errtryhelp(&format!(
                            "option '--{}' doesn't allow an argument",
                            LONGOPTS[idx].0
                        ));
                    }
                    match LONGOPTS[idx].1 {
                        b'q' => quiet = true,
                        OPT_NOFOLLOW => nofollow = true,
                        b'd' => fs_devno = true,
                        b'x' => dev_devno = true,
                        b'h' => usage(),
                        b'V' => version(),
                        _ => unreachable!(),
                    }
                    i += 1;
                }
                Err(names) if names.is_empty() => {
                    errtryhelp(&format!("unrecognized option '--{}'", name_s));
                }
                Err(names) => {
                    let list: Vec<String> = names.iter().map(|n| format!("'--{}'", n)).collect();
                    errtryhelp(&format!(
                        "option '--{}' is ambiguous; possibilities: {}",
                        name_s,
                        list.join(" ")
                    ));
                }
            }
            continue;
        }
        // short option cluster
        for &b in &a[1..] {
            let c = b as char;
            match c {
                'q' => quiet = true,
                'd' => fs_devno = true,
                'x' => dev_devno = true,
                'h' => usage(),
                'V' => version(),
                _ => {
                    errtryhelp(&format!("invalid option -- '{}'", c));
                }
            }
        }
        i += 1;
    }

    if operands.len() != 1 {
        warnx("bad usage");
        tryhelp();
    }
    if nofollow && dev_devno {
        err("--devno and --nofollow are mutually exclusive");
    }

    let path = String::from_utf8_lossy(&operands[0]).into_owned();
    let st = match stat_path(&path, nofollow) {
        Ok(s) => s,
        Err(e) => {
            if !quiet {
                eprintln!("{}: {}: {}", prog(), path, errno_str(&e));
            }
            exit(1);
        }
    };

    if dev_devno {
        if !is_block_device(st.mode) {
            if !quiet {
                warnx(&format!("{}: not a block device", path));
            }
            exit(EXIT_NOMNT);
        }
        out(&format!("{}:{}\n", dev_major(st.rdev), dev_minor(st.rdev)));
        exit(0);
    }

    let is_link = nofollow && is_symlink(st.mode);
    let dev = if is_link {
        None
    } else {
        dir_to_device(&path, &st)
    };

    match dev {
        None => {
            if !quiet {
                out(&format!("{} is not a mountpoint\n", path));
            }
            exit(EXIT_NOMNT);
        }
        Some(d) => {
            if fs_devno {
                out(&format!("{}:{}\n", dev_major(d), dev_minor(d)));
            } else if !quiet {
                out(&format!("{} is a mountpoint\n", path));
            }
            exit(0);
        }
    }
}
