//! Command-line interface for the SigmaOS plain-text formatter.

use sigmaos_fmt_lib::{Fmt, Opts, WIDTH};
use std::fs::File;
use std::io::{self, Read, Write};

const MAX_WIDTH: usize = 5000;
const VERSION: &str = env!("CARGO_PKG_VERSION");

struct CliOptions {
    format: Opts,
    files: Vec<String>,
    help: bool,
    version: bool,
}

fn parse_width(value: &str, option: &str) -> Result<usize, String> {
    let width = value
        .parse::<usize>()
        .map_err(|_| format!("{option}: expected a positive integer, got '{value}'"))?;
    if width == 0 || width > MAX_WIDTH {
        return Err(format!("{option}: width must be between 1 and {MAX_WIDTH}"));
    }
    Ok(width)
}

fn take_value<I>(args: &mut I, inline: Option<&str>, option: &str) -> Result<String, String>
where
    I: Iterator<Item = String>,
{
    inline
        .map(str::to_owned)
        .or_else(|| args.next())
        .ok_or_else(|| format!("{option}: missing value"))
}

fn parse_args<I>(mut args: I) -> Result<CliOptions, String>
where
    I: Iterator<Item = String>,
{
    let mut format = Opts::default();
    let mut files = Vec::new();
    let mut width_explicit = false;
    let mut end_options = false;
    let mut help = false;
    let mut version = false;

    while let Some(arg) = args.next() {
        if end_options || arg == "-" || !arg.starts_with('-') {
            files.push(arg);
            continue;
        }
        if arg == "--" {
            end_options = true;
            continue;
        }
        match arg.as_str() {
            "-h" | "--help" => help = true,
            "--version" => version = true,
            "-c" | "--crown" => format.crown = true,
            "-t" | "--tagged" => format.tagged = true,
            "-s" | "--split-only" => format.split = true,
            "-u" | "--uniform-spacing" => format.uniform = true,
            "-w" | "--width" => {
                let value = take_value(&mut args, None, &arg)?;
                format.max_width = parse_width(&value, &arg)?;
                width_explicit = true;
            }
            "-g" | "--goal" => {
                let value = take_value(&mut args, None, &arg)?;
                format.goal_width = Some(parse_width(&value, &arg)?);
            }
            "-p" | "--prefix" => {
                format.prefix = Some(take_value(&mut args, None, &arg)?);
            }
            _ if arg.starts_with("--width=") => {
                format.max_width = parse_width(&arg[8..], "--width")?;
                width_explicit = true;
            }
            _ if arg.starts_with("--goal=") => {
                format.goal_width = Some(parse_width(&arg[7..], "--goal")?);
            }
            _ if arg.starts_with("--prefix=") => {
                format.prefix = Some(arg[9..].to_owned());
            }
            _ if arg.starts_with("-w") && arg.len() > 2 => {
                format.max_width = parse_width(&arg[2..], "-w")?;
                width_explicit = true;
            }
            _ if arg.starts_with("-g") && arg.len() > 2 => {
                format.goal_width = Some(parse_width(&arg[2..], "-g")?);
            }
            _ if arg.starts_with("-p") && arg.len() > 2 => {
                format.prefix = Some(arg[2..].to_owned());
            }
            _ => return Err(format!("unknown option '{arg}'")),
        }
    }

    if format.crown && format.tagged {
        return Err("-c/--crown and -t/--tagged cannot be combined".into());
    }
    if let Some(goal) = format.goal_width {
        if goal > MAX_WIDTH {
            return Err(format!("-g/--goal: width must not exceed {MAX_WIDTH}"));
        }
        if !width_explicit {
            format.max_width = (goal + 10).min(MAX_WIDTH);
        } else if goal > format.max_width {
            return Err("-g/--goal must not exceed -w/--width".into());
        }
    }

    Ok(CliOptions {
        format,
        files,
        help,
        version,
    })
}

fn usage(mut writer: impl Write) -> io::Result<()> {
    writeln!(
        writer,
        "SigmaOS-fmt {VERSION}\nReflow plain-text paragraphs.\n\n\
         Usage: sigmaos-fmt [OPTION]... [FILE]...\n\
         With no FILE, read standard input.\n\n\
         -c, --crown              preserve the first line's indentation pattern\n\
         -t, --tagged             preserve a distinct first-line indentation\n\
         -s, --split-only         treat each input line as a separate paragraph\n\
         -u, --uniform-spacing    normalize inter-word spacing\n\
         -w, --width=WIDTH        set maximum line width (default {WIDTH})\n\
         -g, --goal=WIDTH         set preferred line width\n\
         -p, --prefix=PREFIX      reflow only paragraphs with this prefix\n\
         -h, --help               display this help and exit\n\
             --version            display version information and exit"
    )
}

fn read_input(path: &str) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    if path == "-" {
        io::stdin().read_to_end(&mut bytes)?;
    } else {
        File::open(path)?.read_to_end(&mut bytes)?;
    }
    Ok(bytes)
}

fn run() -> Result<(), String> {
    let options = parse_args(std::env::args().skip(1))?;
    if options.help {
        usage(io::stdout().lock()).map_err(|error| error.to_string())?;
        return Ok(());
    }
    if options.version {
        println!("SigmaOS-fmt {VERSION}");
        return Ok(());
    }

    let files = if options.files.is_empty() {
        vec!["-".to_owned()]
    } else {
        options.files
    };
    let mut stdout = io::stdout().lock();
    for file in files {
        let input = read_input(&file).map_err(|error| format!("{file}: {error}"))?;
        let output = Fmt::new(options.format.clone()).process(&input);
        stdout
            .write_all(&output)
            .map_err(|error| format!("standard output: {error}"))?;
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("SigmaOS-fmt: {error}");
        std::process::exit(2);
    }
}
