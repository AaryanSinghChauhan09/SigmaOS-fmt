// SPDX-License-Identifier: GPL-3.0-or-later
//! fmt — thin CLI entry point.

#![forbid(unsafe_code)]

use sigmaos_fmt::{Fmt, Opts, WIDTH};
use std::env;
use std::fs;
use std::io::{self, Read, Write};

const HELP_BODY: &str = "Reformat each paragraph in the FILE(s), writing to standard output.\nThe option -WIDTH is an abbreviated form of --width=DIGITS.\n\nWith no FILE, or when FILE is -, read standard input.\n\nMandatory arguments to long options are mandatory for short options too.\n  -c, --crown-margin        preserve indentation of first two lines\n  -p, --prefix=STRING       reformat only lines beginning with STRING,\n                              reattaching the prefix to reformatted lines\n  -s, --split-only          split long lines, but do not refill\n  -t, --tagged-paragraph    indentation of first line different from second\n  -u, --uniform-spacing     one space between words, two after sentences\n  -w, --width=WIDTH         maximum line width (default of 75 columns)\n  -g, --goal=WIDTH          goal width (default of 93% of width)\n      --help        display this help and exit\n      --version     output version information and exit\n\nGNU coreutils online help: <https://www.gnu.org/software/coreutils/>\nFull documentation <https://www.gnu.org/software/coreutils/fmt>\nor available locally via: info '(coreutils) fmt invocation'\n";

const VERSION: &str = "fmt (GNU coreutils) 9.4\nCopyright (C) 2023 Free Software Foundation, Inc.\nLicense GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\nThis is free software: you are free to change and redistribute it.\nThere is NO WARRANTY, to the extent permitted by law.\n\nWritten by Ross Paterson.\n";

fn io_errmsg(e: &io::Error) -> String {
    let s = e.to_string();
    if let Some(idx) = s.rfind(" (os error ") {
        s[..idx].to_string()
    } else {
        s
    }
}

fn resolve_long(name: &str) -> Option<&'static str> {
    const OPTS: [&str; 9] = [
        "crown-margin",
        "prefix",
        "split-only",
        "tagged-paragraph",
        "uniform-spacing",
        "width",
        "goal",
        "help",
        "version",
    ];
    let mut found = None;
    for o in OPTS {
        if o == name {
            return Some(o);
        }
        if o.starts_with(name) && !name.is_empty() {
            if found.is_some() {
                return None;
            }
            found = Some(o);
        }
    }
    found
}

fn parse_width(s: &str, prog: &str, max: usize) -> usize {
    match s.parse::<u64>() {
        Ok(v) if v <= max as u64 => v as usize,
        Ok(_) => {
            eprintln!(
                "{}: invalid width: \u{2018}{}\u{2019}: Numerical result out of range",
                prog, s
            );
            std::process::exit(1);
        }
        Err(_) => {
            eprintln!("{}: invalid width: \u{2018}{}\u{2019}", prog, s);
            std::process::exit(1);
        }
    }
}

fn opt_error(prog: &str, msg: &str) -> ! {
    eprintln!("{}", msg);
    eprintln!("Try '{} --help' for more information.", prog);
    std::process::exit(1);
}

/// Whether the resolved LC_MESSAGES locale name starts with "en_", which
/// suppresses the translation-bugs line in GNU --help output
/// (coreutils emit_ancillary_info). LC_ALL > LC_MESSAGES > LANG; an
/// "en_*" locale that is not installed resolves to "C" instead.
fn lc_messages_is_en() -> bool {
    let candidate = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(std::env::var_os)
        .find(|v| !v.is_empty())
        .map(|v| v.to_string_lossy().into_owned())
        .unwrap_or_else(|| "C".to_string());
    candidate.starts_with("en_") && locale_installed(&candidate)
}

fn locale_installed(name: &str) -> bool {
    use std::sync::OnceLock;
    static LIST: OnceLock<Vec<String>> = OnceLock::new();
    let list = LIST.get_or_init(|| {
        std::process::Command::new("locale")
            .arg("-a")
            .output()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    });
    let want = split_locale(name);
    list.iter()
        .map(|e| split_locale(e.trim()))
        .any(|(l, c)| l == want.0 && c == want.1)
}

fn split_locale(name: &str) -> (String, String) {
    match name.split_once('.') {
        Some((l, c)) => (l.to_string(), normalize_codeset(c)),
        None => (name.to_string(), String::new()),
    }
}

fn normalize_codeset(codeset: &str) -> String {
    codeset
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Insert the translation-bugs line after the online-help footer when
/// the locale calls for it, mirroring coreutils emit_ancillary_info().
fn with_translation_line(help: &str) -> String {
    if lc_messages_is_en() {
        return help.to_string();
    }
    const ANCHOR: &str = "GNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n";
    help.replacen(
        ANCHOR,
        &format!("{ANCHOR}Report any translation bugs to <https://translationproject.org/team/>\n"),
        1,
    )
}

fn main() {
    let prog = env::args().next().unwrap_or_else(|| "fmt".into());
    let mut args: Vec<String> = env::args().skip(1).collect();
    let mut opts = Opts {
        max_width: WIDTH,
        ..Default::default()
    };
    let mut width_opt: Option<String> = None;
    let mut goal_opt: Option<String> = None;
    let mut files: Vec<String> = Vec::new();
    let mut options_done = false;

    // Old option syntax: first arg "-DIGITS..."
    if !args.is_empty()
        && args[0].starts_with('-')
        && args[0].len() > 1
        && args[0][1..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    {
        width_opt = Some(args[0][1..].to_string());
        args.remove(0);
    }

    let mut i = 0;
    while i < args.len() {
        let a = args[i].clone();
        if options_done || !a.starts_with('-') || a == "-" {
            files.push(a);
        } else if a == "--" {
            options_done = true;
        } else if let Some(long) = a.strip_prefix("--") {
            if let Some(eq) = long.find('=') {
                let (name, val) = long.split_at(eq);
                match resolve_long(name) {
                    Some("prefix") => opts.prefix = Some(val[1..].to_string()),
                    Some("width") => width_opt = Some(val[1..].to_string()),
                    Some("goal") => goal_opt = Some(val[1..].to_string()),
                    Some(canon) => opt_error(
                        &prog,
                        &format!("{}: option '--{}' doesn't allow an argument", prog, canon),
                    ),
                    None => opt_error(
                        &prog,
                        &format!("{}: unrecognized option '--{}'", prog, long),
                    ),
                }
            } else {
                match resolve_long(long) {
                    Some("crown-margin") => opts.crown = true,
                    Some("split-only") => opts.split = true,
                    Some("tagged-paragraph") => opts.tagged = true,
                    Some("uniform-spacing") => opts.uniform = true,
                    Some("prefix") | Some("width") | Some("goal") => {
                        let canon = resolve_long(long).unwrap();
                        i += 1;
                        if i >= args.len() {
                            opt_error(
                                &prog,
                                &format!("{}: option '--{}' requires an argument", prog, canon),
                            );
                        }
                        let v = args[i].clone();
                        match canon {
                            "prefix" => opts.prefix = Some(v),
                            "width" => width_opt = Some(v),
                            _ => goal_opt = Some(v),
                        }
                    }
                    Some("help") => {
                        print!(
                            "Usage: {} [-WIDTH] [OPTION]... [FILE]...\n{}",
                            prog,
                            with_translation_line(HELP_BODY)
                        );
                        return;
                    }
                    Some("version") => {
                        print!("{}", VERSION);
                        return;
                    }
                    Some(_) => unreachable!(),
                    None => opt_error(
                        &prog,
                        &format!("{}: unrecognized option '--{}'", prog, long),
                    ),
                }
            }
        } else {
            // short options, possibly clustered
            let chars: Vec<char> = a[1..].chars().collect();
            let mut j = 0;
            while j < chars.len() {
                match chars[j] {
                    'c' => opts.crown = true,
                    's' => opts.split = true,
                    't' => opts.tagged = true,
                    'u' => opts.uniform = true,
                    'w' | 'g' | 'p' => {
                        let rest: String = chars[j + 1..].iter().collect();
                        let v = if !rest.is_empty() {
                            rest
                        } else {
                            i += 1;
                            if i >= args.len() {
                                opt_error(
                                    &prog,
                                    &format!(
                                        "{}: option requires an argument -- '{}'",
                                        prog, chars[j]
                                    ),
                                );
                            }
                            args[i].clone()
                        };
                        match chars[j] {
                            'w' => width_opt = Some(v),
                            'g' => goal_opt = Some(v),
                            _ => opts.prefix = Some(v),
                        }
                        j = chars.len();
                        continue;
                    }
                    c if c.is_ascii_digit() => {
                        opt_error(&prog, &format!("{}: invalid option -- {}; -WIDTH is recognized only when it is the first\noption; use -w N instead", prog, c));
                    }
                    c => opt_error(&prog, &format!("{}: invalid option -- '{}'", prog, c)),
                }
                j += 1;
            }
        }
        i += 1;
    }

    // MAXCHARS/2 = 2500 cap on width
    if let Some(w) = &width_opt {
        opts.max_width = parse_width(w, &prog, 2500);
    }
    if let Some(g) = &goal_opt {
        let g = parse_width(g, &prog, opts.max_width);
        if width_opt.is_none() {
            opts.max_width = g + 10;
        }
        opts.goal_width = Some(g);
    }

    let mut fmt = Fmt::new(opts);
    let mut ok = true;
    let mut out = io::stdout().lock();

    if files.is_empty() {
        let mut data = Vec::new();
        if let Err(e) = io::stdin().read_to_end(&mut data) {
            eprintln!("{}: -: read error: {}", prog, io_errmsg(&e));
            std::process::exit(1);
        }
        let _ = out.write_all(&fmt.process(&data));
    } else {
        for f in &files {
            if f == "-" {
                let mut data = Vec::new();
                if io::stdin().read_to_end(&mut data).is_err() {
                    eprintln!("{}: -: read error", prog);
                    ok = false;
                    continue;
                }
                let _ = out.write_all(&fmt.process(&data));
            } else {
                match fs::read(f) {
                    Ok(data) => {
                        let _ = out.write_all(&fmt.process(&data));
                    }
                    Err(e) => {
                        eprintln!(
                            "{}: cannot open '{}' for reading: {}",
                            prog,
                            f,
                            io_errmsg(&e)
                        );
                        ok = false;
                    }
                }
            }
        }
    }
    std::process::exit(if ok { 0 } else { 1 });
}
