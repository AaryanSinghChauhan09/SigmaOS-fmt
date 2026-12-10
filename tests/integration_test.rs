//! Integration coverage for the library and command-line entry point.

use sigmaos_fmt_lib::{Fmt, Opts, WIDTH};
use std::io::Write;
use std::process::{Command, Stdio};

fn format(input: &[u8], opts: Opts) -> String {
    String::from_utf8(Fmt::new(opts).process(input)).expect("formatter preserves UTF-8 input")
}

#[test]
fn default_options_use_the_documented_width() {
    // Arrange
    let opts = Opts::default();

    // Act / Assert
    assert_eq!(opts.max_width, WIDTH);
}

#[test]
fn wraps_words_without_losing_content() {
    // Arrange
    let input = b"alpha beta gamma delta epsilon zeta eta theta";
    let opts = Opts {
        max_width: 15,
        ..Opts::default()
    };

    // Act
    let output = format(input, opts);

    // Assert
    assert!(output.lines().all(|line| line.len() <= 15));
    assert_eq!(
        output.split_whitespace().collect::<Vec<_>>(),
        input
            .split(|b| *b == b' ')
            .map(|w| std::str::from_utf8(w).unwrap())
            .collect::<Vec<_>>()
    );
}

#[test]
fn preserves_paragraph_breaks() {
    // Arrange
    let input = b"first paragraph has words\nthat continue\n\nsecond paragraph stays separate\n";

    // Act
    let output = format(input, Opts::default());

    // Assert
    assert!(output.contains("\n\n"));
    assert!(output.contains("first paragraph"));
    assert!(output.contains("second paragraph"));
}

#[test]
fn split_mode_keeps_adjacent_input_lines_separate() {
    // Arrange
    let input = b"alpha beta gamma\ndelta epsilon zeta\n";
    let opts = Opts {
        split: true,
        ..Opts::default()
    };

    // Act
    let output = format(input, opts);

    // Assert
    assert_eq!(output.lines().count(), 2);
}

#[test]
fn crown_mode_keeps_the_two_line_indent() {
    // Arrange
    let input = b"  alpha beta gamma delta\n  epsilon zeta eta theta\n";
    let opts = Opts {
        max_width: 12,
        crown: true,
        ..Opts::default()
    };

    // Act / Assert
    assert_eq!(
        format(input, opts),
        "  alpha\n  beta\n  gamma\n  delta\n  epsilon\n  zeta\n  eta theta\n"
    );
}

#[test]
fn tagged_mode_uses_a_secondary_indent_after_the_first_line() {
    // Arrange
    let input = b"  alpha beta gamma delta\n  epsilon zeta eta theta\n";
    let opts = Opts {
        max_width: 12,
        tagged: true,
        ..Opts::default()
    };

    // Act / Assert
    assert_eq!(
        format(input, opts),
        "  alpha\nbeta gamma\ndelta\n  epsilon\nzeta eta\ntheta\n"
    );
}

#[test]
fn prefix_mode_leaves_nonmatching_lines_untouched() {
    // Arrange
    let input = b"> alpha beta gamma delta epsilon\nplain line remains unchanged\n";
    let opts = Opts {
        max_width: 18,
        prefix: Some("> ".into()),
        ..Opts::default()
    };

    // Act
    let output = format(input, opts);

    // Assert
    assert!(output.contains("plain line remains unchanged\n"));
    assert!(output.lines().filter(|line| line.starts_with("> ")).count() > 1);
}

#[test]
fn uniform_spacing_normalizes_runs_of_spaces() {
    // Arrange
    let input = b"alpha   beta     gamma\n";
    let opts = Opts {
        uniform: true,
        max_width: 75,
        ..Opts::default()
    };

    // Act
    let output = format(input, opts);

    // Assert
    assert_eq!(output, "alpha beta gamma\n");
}

#[test]
fn cli_reads_stdin_and_applies_width_option() {
    // Arrange
    let mut child = Command::new(env!("CARGO_BIN_EXE_sigmaos-fmt"))
        .args(["-w", "12"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("CLI should start");
    child
        .stdin
        .take()
        .expect("stdin should be piped")
        .write_all(b"one two three four five six seven")
        .expect("input should be written");

    // Act
    let output = child.wait_with_output().expect("CLI should finish");

    // Assert
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("CLI output is UTF-8");
    assert!(text.lines().all(|line| line.len() <= 12));
}

#[test]
fn cli_rejects_invalid_widths() {
    // Arrange / Act
    let output = Command::new(env!("CARGO_BIN_EXE_sigmaos-fmt"))
        .args(["--width", "0"])
        .output()
        .expect("CLI should start");

    // Assert
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("width must be between"));
}

#[test]
fn formatter_instance_can_process_multiple_inputs() {
    // Arrange
    let mut formatter = Fmt::new(Opts::default());

    // Act
    let first = formatter.process(b"first input text");
    let second = formatter.process(b"second input text");

    // Assert
    assert_eq!(first, b"first input text\n");
    assert_eq!(second, b"second input text\n");
}

#[test]
fn long_words_are_preserved_without_buffer_overflow() {
    // Arrange
    let input = vec![b'x'; 5001];
    let mut expected = input.clone();
    expected.push(b'\n');

    // Act
    let output = Fmt::new(Opts {
        max_width: 20,
        ..Opts::default()
    })
    .process(&input);

    // Assert
    assert_eq!(output, expected);
}
