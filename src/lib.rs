// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 1994-2026 Free Software Foundation, Inc.
// The paragraph formatting algorithm was written by Ross Paterson.
// SigmaOS-specific Rust and CLI integration is maintained by SigmaOS.
//! SigmaOS plain-text paragraph formatter.
//!
//! Knuth-style paragraph optimization with a per-line cost model, crown,
//! tagged, split, and uniform modes, prefix filtering, and tab re-introduction.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Default longest permitted line length.
pub const WIDTH: usize = 75;
/// Prefer lines to be this percent shorter than max width.
pub const LEEWAY: usize = 7;
/// Default secondary indent for tagged paragraphs.
const DEF_INDENT: i64 = 3;
const MAXWORDS: usize = 1000;
const MAXCHARS: usize = 5000;
const TABWIDTH: i64 = 8;

type Cost = i64;
const MAXCOST: Cost = i64::MAX;

const fn sqr(n: Cost) -> Cost {
    n * n
}
const fn equiv(n: Cost) -> Cost {
    sqr(n)
}
const fn short_cost(n: Cost) -> Cost {
    equiv(n * 10)
}
const fn ragged_cost(n: Cost) -> Cost {
    short_cost(n) / 2
}
const LINE_COST: Cost = equiv(70);
const WIDOW_DIV: Cost = equiv(200);
const ORPHAN_DIV: Cost = equiv(150);
const SENTENCE_BONUS: Cost = equiv(50);
const NOBREAK_COST: Cost = equiv(600);
const PAREN_BONUS: Cost = equiv(40);
const PUNCT_BONUS: Cost = equiv(40);
const LINE_CREDIT: Cost = equiv(3);

/// Filter options mirroring fmt's command-line flags.
#[derive(Debug, Clone)]
pub struct Opts {
    /// `-c`: first two lines may have different indent.
    pub crown: bool,
    /// `-t`: first two lines must have different indent.
    pub tagged: bool,
    /// `-s`: each line is a paragraph on its own.
    pub split: bool,
    /// `-u`: don't preserve inter-word spacing.
    pub uniform: bool,
    /// `-w`: maximum line width (default 75).
    pub max_width: usize,
    /// `-g`: goal width (default 93% of width).
    pub goal_width: Option<usize>,
    /// `-p`: only reformat lines beginning with this prefix.
    pub prefix: Option<String>,
}

impl Default for Opts {
    fn default() -> Self {
        Self {
            crown: false,
            tagged: false,
            split: false,
            uniform: false,
            max_width: WIDTH,
            goal_width: None,
            prefix: None,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Word {
    text: usize,
    length: i64,
    space: i64,
    paren: bool,
    period: bool,
    punct: bool,
    final_: bool,
    line_length: i64,
    best_cost: Cost,
    next_break: usize,
}

/// Paragraph formatter state.
pub struct Fmt {
    opts: Opts,
    crown: bool,
    tagged: bool,
    split: bool,
    uniform: bool,
    prefix: Vec<u8>,
    prefix_full_length: i64,
    prefix_lead_space: i64,
    prefix_length: i64,
    goal_width: i64,
    max_width: i64,
    in_column: i64,
    out_column: i64,
    parabuf: Vec<u8>,
    wptr: usize,
    word: Vec<Word>,
    word_limit: usize,
    tabs: bool,
    prefix_indent: i64,
    first_indent: i64,
    other_indent: i64,
    next_char: i32,
    next_prefix_indent: i64,
    last_line_length: i64,
    // input stream state
    data: Vec<u8>,
    pos: usize,
    out: Vec<u8>,
}

fn isopen(c: u8) -> bool {
    matches!(c, b'(' | b'[' | b'`' | b'"' | b'\'')
}
fn isclose(c: u8) -> bool {
    matches!(c, b')' | b']' | b'\'' | b'"')
}
fn isperiod(c: u8) -> bool {
    matches!(c, b'.' | b'?' | b'!')
}
fn ispunct(c: u8) -> bool {
    c.is_ascii_punctuation()
}
fn c_isspace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

impl Fmt {
    /// Create a formatter from options.
    pub fn new(opts: Opts) -> Self {
        let mut f = Fmt {
            crown: opts.crown,
            tagged: opts.tagged,
            split: opts.split,
            uniform: opts.uniform,
            prefix: Vec::new(),
            prefix_full_length: 0,
            prefix_lead_space: 0,
            prefix_length: 0,
            goal_width: 0,
            max_width: opts.max_width.clamp(1, MAXCHARS) as i64,
            in_column: 0,
            out_column: 0,
            parabuf: vec![0; MAXCHARS],
            wptr: 0,
            word: vec![Word::default(); MAXWORDS],
            word_limit: 0,
            tabs: false,
            prefix_indent: 0,
            first_indent: 0,
            other_indent: 0,
            next_char: 0,
            next_prefix_indent: 0,
            last_line_length: 0,
            data: Vec::new(),
            pos: 0,
            out: Vec::new(),
            opts,
        };
        f.set_prefix();
        let mw = f.max_width as usize;
        let default_goal = mw * (2 * (100 - LEEWAY) + 1) / 200;
        f.goal_width = f.opts.goal_width.unwrap_or(default_goal).clamp(1, mw) as i64;
        f
    }

    fn set_prefix(&mut self) {
        let p = self.opts.prefix.clone().unwrap_or_default().into_bytes();
        let mut start = 0;
        self.prefix_lead_space = 0;
        while start < p.len() && p[start] == b' ' {
            self.prefix_lead_space += 1;
            start += 1;
        }
        let mut end = p.len();
        while end > start && p[end - 1] == b' ' {
            end -= 1;
        }
        self.prefix = p[start..end].to_vec();
        self.prefix_full_length = self.prefix.len() as i64;
        self.prefix_length = self.prefix.len() as i64;
    }

    fn getc(&mut self) -> i32 {
        if self.pos >= self.data.len() {
            -1
        } else {
            let c = self.data[self.pos] as i32;
            self.pos += 1;
            c
        }
    }

    /// Process one input file's bytes; returns formatted output.
    pub fn process(&mut self, data: &[u8]) -> Vec<u8> {
        self.data = data.to_vec();
        self.pos = 0;
        self.out.clear();
        self.tabs = false;
        self.in_column = 0;
        self.out_column = 0;
        self.wptr = 0;
        self.word_limit = 0;
        self.other_indent = 0;
        self.prefix_indent = 0;
        self.first_indent = 0;
        self.last_line_length = 0;
        self.next_char = self.get_prefix();
        while self.get_paragraph() {
            self.fmt_paragraph();
            self.put_paragraph(self.word_limit);
        }
        std::mem::take(&mut self.out)
    }

    fn set_other_indent(&mut self, same_paragraph: bool) {
        if self.split {
            self.other_indent = self.first_indent;
        } else if self.crown {
            self.other_indent = if same_paragraph {
                self.in_column
            } else {
                self.first_indent
            };
        } else if self.tagged {
            if same_paragraph && self.in_column != self.first_indent {
                self.other_indent = self.in_column;
            } else if self.other_indent == self.first_indent {
                self.other_indent = if self.first_indent == 0 {
                    DEF_INDENT
                } else {
                    0
                };
            }
        } else {
            self.other_indent = self.first_indent;
        }
    }

    fn get_paragraph(&mut self) -> bool {
        self.last_line_length = 0;
        let mut c = self.next_char;
        while c == b'\n' as i32
            || c == -1
            || self.next_prefix_indent < self.prefix_lead_space
            || self.in_column < self.next_prefix_indent + self.prefix_full_length
        {
            c = self.copy_rest(c);
            if c == -1 {
                self.next_char = -1;
                return false;
            }
            self.out.push(b'\n');
            c = self.get_prefix();
        }
        self.prefix_indent = self.next_prefix_indent;
        self.first_indent = self.in_column;
        self.wptr = 0;
        self.word_limit = 0;
        c = self.get_line(c);
        let same = self.same_para(c);
        self.set_other_indent(same);
        if !self.split {
            if self.crown {
                if same {
                    loop {
                        c = self.get_line(c);
                        if !(self.same_para(c) && self.in_column == self.other_indent) {
                            break;
                        }
                    }
                }
            } else if self.tagged {
                if same && self.in_column != self.first_indent {
                    loop {
                        c = self.get_line(c);
                        if !(self.same_para(c) && self.in_column == self.other_indent) {
                            break;
                        }
                    }
                }
            } else {
                while self.same_para(c) && self.in_column == self.other_indent {
                    c = self.get_line(c);
                }
            }
        }
        let last = self.word_limit - 1;
        self.word[last].period = true;
        self.word[last].final_ = true;
        self.next_char = c;
        true
    }

    fn copy_rest(&mut self, mut c: i32) -> i32 {
        self.out_column = 0;
        if self.in_column > self.next_prefix_indent || (c != b'\n' as i32 && c != -1) {
            self.put_space(self.next_prefix_indent);
            for &pc in &self.prefix.clone() {
                if self.out_column == self.in_column {
                    break;
                }
                self.out.push(pc);
                self.out_column += 1;
            }
            if c != -1 && c != b'\n' as i32 {
                self.put_space(self.in_column - self.out_column);
            }
            if c == -1 && self.in_column >= self.next_prefix_indent + self.prefix_length {
                self.out.push(b'\n');
            }
        }
        while c != b'\n' as i32 && c != -1 {
            self.out.push(c as u8);
            c = self.getc();
        }
        c
    }

    fn same_para(&self, c: i32) -> bool {
        self.next_prefix_indent == self.prefix_indent
            && self.in_column >= self.next_prefix_indent + self.prefix_full_length
            && c != b'\n' as i32
            && c != -1
    }

    fn get_line(&mut self, mut c: i32) -> i32 {
        let end_of_parabuf = MAXCHARS;
        let end_of_word = MAXWORDS - 2;
        loop {
            // scan word
            self.word[self.word_limit].text = self.wptr;
            loop {
                if self.wptr == end_of_parabuf {
                    self.set_other_indent(true);
                    self.flush_paragraph();
                }
                self.parabuf[self.wptr] = c as u8;
                self.wptr += 1;
                c = self.getc();
                if c == -1 || c_isspace(c as u8) {
                    break;
                }
            }
            self.word[self.word_limit].length =
                (self.wptr - self.word[self.word_limit].text) as i64;
            self.in_column += self.word[self.word_limit].length;
            self.check_punctuation(self.word_limit);
            // scan inter-word space
            let start = self.in_column;
            c = self.get_space(c);
            let wl = self.word_limit;
            self.word[wl].space = self.in_column - start;
            self.word[wl].final_ =
                c == -1 || (self.word[wl].period && (c == b'\n' as i32 || self.word[wl].space > 1));
            if c == b'\n' as i32 || c == -1 || self.uniform {
                self.word[wl].space = if self.word[wl].final_ { 2 } else { 1 };
            }
            if self.word_limit == end_of_word {
                self.set_other_indent(true);
                self.flush_paragraph();
            }
            self.word_limit += 1;
            if c == b'\n' as i32 || c == -1 {
                break;
            }
        }
        self.get_prefix()
    }

    fn get_prefix(&mut self) -> i32 {
        self.in_column = 0;
        let first_char = self.getc();
        let mut c = self.get_space(first_char);
        if self.prefix_length == 0 {
            self.next_prefix_indent = if self.prefix_lead_space < self.in_column {
                self.prefix_lead_space
            } else {
                self.in_column
            };
        } else {
            self.next_prefix_indent = self.in_column;
            for &pc in &self.prefix.clone() {
                if c as u8 != pc {
                    return c;
                }
                self.in_column += 1;
                c = self.getc();
            }
            c = self.get_space(c);
        }
        c
    }

    fn get_space(&mut self, mut c: i32) -> i32 {
        loop {
            if c == b' ' as i32 {
                self.in_column += 1;
            } else if c == b'\t' as i32 {
                self.tabs = true;
                self.in_column = (self.in_column / TABWIDTH + 1) * TABWIDTH;
            } else {
                return c;
            }
            c = self.getc();
        }
    }

    fn check_punctuation(&mut self, wi: usize) {
        let start = self.word[wi].text;
        let mut finish = start + self.word[wi].length as usize - 1;
        let fin = self.parabuf[finish];
        self.word[wi].paren = isopen(self.parabuf[start]);
        self.word[wi].punct = ispunct(fin);
        while finish > start && isclose(self.parabuf[finish]) {
            finish -= 1;
        }
        self.word[wi].period = isperiod(self.parabuf[finish]);
    }

    fn flush_paragraph(&mut self) {
        if self.word_limit == 0 {
            // single word (or none): dump parabuf verbatim
            self.out.extend_from_slice(&self.parabuf[..self.wptr]);
            self.wptr = 0;
            return;
        }
        self.fmt_paragraph();
        // choose split point
        let mut split_point = self.word_limit;
        let mut best_break = MAXCOST;
        let mut w = self.word[0].next_break;
        while w != self.word_limit {
            let nb = self.word[w].next_break;
            let diff = self.word[w].best_cost - self.word[nb].best_cost;
            if diff < best_break {
                split_point = w;
                best_break = diff;
            }
            if best_break <= MAXCOST - LINE_CREDIT {
                best_break += LINE_CREDIT;
            }
            w = nb;
        }
        self.put_paragraph(split_point);
        // memmove parabuf tail down
        let shift = self.word[split_point].text;
        let tail = self.wptr - shift;
        self.parabuf.copy_within(shift..self.wptr, 0);
        self.wptr = tail;
        for i in split_point..=self.word_limit {
            self.word[i].text -= shift;
        }
        // memmove words down
        let count = self.word_limit + 1 - split_point;
        let mut tmp = vec![Word::default(); count];
        tmp.copy_from_slice(&self.word[split_point..split_point + count]);
        self.word[..count].copy_from_slice(&tmp);
        self.word_limit -= split_point;
    }

    fn fmt_paragraph(&mut self) {
        let wl = self.word_limit;
        self.word[wl].best_cost = 0;
        let saved_length = self.word[wl].length;
        self.word[wl].length = self.max_width; // sentinel
        if wl == 0 {
            self.word[wl].length = saved_length;
            return;
        }
        for start in (0..wl).rev() {
            let mut best = MAXCOST;
            let mut len = if start == 0 {
                self.first_indent
            } else {
                self.other_indent
            };
            let mut w = start;
            len += self.word[w].length;
            loop {
                w += 1;
                let mut wcost = self.line_cost(w, len) + self.word[w].best_cost;
                if start == 0 && self.last_line_length > 0 {
                    wcost += ragged_cost(len - self.last_line_length);
                }
                if wcost < best {
                    best = wcost;
                    self.word[start].next_break = w;
                    self.word[start].line_length = len;
                }
                if w == wl {
                    break;
                }
                len += self.word[w - 1].space + self.word[w].length;
                if len >= self.max_width {
                    break;
                }
            }
            self.word[start].best_cost = best + self.base_cost(start);
        }
        self.word[wl].length = saved_length;
    }

    fn base_cost(&self, this: usize) -> Cost {
        let mut cost = LINE_COST;
        if this > 0 {
            if self.word[this - 1].period {
                if self.word[this - 1].final_ {
                    cost -= SENTENCE_BONUS;
                } else {
                    cost += NOBREAK_COST;
                }
            } else if self.word[this - 1].punct {
                cost -= PUNCT_BONUS;
            } else if this > 1 && self.word[this - 2].final_ {
                cost += WIDOW_DIV / (self.word[this - 1].length + 2);
            }
        }
        if self.word[this].paren {
            cost -= PAREN_BONUS;
        } else if self.word[this].final_ {
            cost += ORPHAN_DIV / (self.word[this].length + 2);
        }
        cost
    }

    fn line_cost(&self, next: usize, len: i64) -> Cost {
        if next == self.word_limit {
            return 0;
        }
        let mut n = self.goal_width - len;
        let mut cost = short_cost(n);
        if self.word[next].next_break != self.word_limit {
            n = len - self.word[next].line_length;
            cost += ragged_cost(n);
        }
        cost
    }

    fn put_paragraph(&mut self, finish: usize) {
        self.put_line(0, self.first_indent);
        let mut w = self.word[0].next_break;
        while w != finish {
            self.put_line(w, self.other_indent);
            w = self.word[w].next_break;
        }
    }

    fn put_line(&mut self, w: usize, indent: i64) {
        self.out_column = 0;
        self.put_space(self.prefix_indent);
        self.out.extend_from_slice(&self.prefix.clone());
        self.out_column += self.prefix_length;
        self.put_space(indent - self.out_column);
        let endline = self.word[w].next_break - 1;
        let mut i = w;
        while i != endline {
            self.put_word(i);
            self.put_space(self.word[i].space);
            i += 1;
        }
        self.put_word(i);
        self.last_line_length = self.out_column;
        self.out.push(b'\n');
    }

    fn put_word(&mut self, w: usize) {
        let start = self.word[w].text;
        let len = self.word[w].length as usize;
        self.out
            .extend_from_slice(&self.parabuf[start..start + len]);
        self.out_column += self.word[w].length;
    }

    fn put_space(&mut self, space: i64) {
        let space_target = self.out_column + space;
        if self.tabs {
            let tab_target = space_target / TABWIDTH * TABWIDTH;
            if self.out_column + 1 < tab_target {
                while self.out_column < tab_target {
                    self.out.push(b'\t');
                    self.out_column = (self.out_column / TABWIDTH + 1) * TABWIDTH;
                }
            }
        }
        while self.out_column < space_target {
            self.out.push(b' ');
            self.out_column += 1;
        }
    }
}
