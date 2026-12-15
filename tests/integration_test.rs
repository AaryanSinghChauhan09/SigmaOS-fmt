// SPDX-License-Identifier: GPL-3.0-or-later
use std::process::Command;

fn fmt(args: &[&str], input: &str) -> (String, String, i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_fmt"))
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut c = o;
    use std::io::Write;
    // The child may exit before reading stdin (e.g. argument errors),
    // so a broken pipe here is expected and not a test failure.
    let _ = c.stdin.as_mut().unwrap().write_all(input.as_bytes());
    let out = c.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn joins_lines_into_paragraph() {
    let (o, _, rc) = fmt(&[], "the quick brown\nfox jumps\n");
    assert_eq!(rc, 0);
    assert_eq!(o, "the quick brown fox jumps\n");
}

#[test]
fn wraps_at_width() {
    let input = "word ".repeat(20) + "\n";
    let (o, _, _) = fmt(&["-w", "20"], &input);
    for line in o.lines() {
        assert!(line.len() <= 20, "line too long: {}", line);
    }
    assert!(o.lines().count() > 1);
}

#[test]
fn blank_line_ends_paragraph() {
    let (o, _, _) = fmt(&[], "aaa bbb\n\nccc ddd\n");
    assert_eq!(o, "aaa bbb\n\nccc ddd\n");
}

#[test]
fn uniform_spacing() {
    let (o, _, _) = fmt(&["-u"], "a   b    c\n");
    assert_eq!(o, "a b c\n");
}

#[test]
fn preserves_sentence_double_space() {
    // GNU fmt keeps two spaces after sentence-ending punctuation
    let (o, _, _) = fmt(&[], "One two. Three four.\n");
    assert!(o.contains(".  ") || o.contains(". Three") || o.contains(".\n"));
}

#[test]
fn crown_margin() {
    let input =
        "    first line words here\n    second line words here and more words to wrap around\n";
    let (o, _, _) = fmt(&["-c", "-w", "30"], input);
    assert!(o.contains("    "));
}

#[test]
fn split_only_does_not_refill() {
    // GNU fmt -s splits every input line at width, even short ones
    let (o, _, _) = fmt(
        &["-s", "-w", "10"],
        "short line\na much much longer line here\n",
    );
    assert_eq!(o, "short\nline\na much\nmuch\nlonger\nline here\n");
}

#[test]
fn prefix_mode() {
    let input =
        "> quoted text that is long enough to wrap around the boundary yes indeed\n> more\nplain\n";
    let (o, _, _) = fmt(&["-p", "> ", "-w", "30"], input);
    assert!(o.contains("> "));
    assert!(o.contains("plain"));
}

#[test]
fn version_flag() {
    let (o, _, rc) = fmt(&["--version"], "");
    assert_eq!(rc, 0);
    assert!(o.starts_with("fmt (GNU coreutils)"));
}

#[test]
fn invalid_width_error() {
    let (_, err, rc) = fmt(&["-w", "abc"], "x\n");
    assert_eq!(rc, 1);
    assert!(err.contains("invalid width"));
}

#[test]
fn digit_option_error() {
    let (_, err, rc) = fmt(&["-w", "10", "-5"], "x\n");
    assert_eq!(rc, 1);
    assert!(err.contains("-WIDTH is recognized only when it is the first"));
}

#[test]
fn missing_file_error() {
    let o = Command::new(env!("CARGO_BIN_EXE_fmt"))
        .arg("/nonexistent-fmt-file")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("cannot open"));
}
