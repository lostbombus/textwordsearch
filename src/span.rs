use rand::prelude::SliceRandom;
use std::cmp::Ordering;

use crate::Grid;

#[derive(Debug, PartialEq, Clone, Copy, Hash, Eq)]
pub enum SpanDir {
    H, V, L, R
}

#[derive(PartialEq, Clone, Debug, Hash, Eq)]
pub struct WordSpan {
    span: Span,
    word: String
}

impl WordSpan {
    pub fn new(word: String, span: &Span) -> Self {
        Self {
            span: *span,
            word,
        }
    }

    pub fn wordspan(&self) -> Option<Vec<(usize,usize,char)>> {
        if self.span.len() != self.word.len() {
            return None;
        }

        let m = self.span.span()?.iter()
            .zip(self.word.chars())
            .map(|((r,c),l)| (*r,*c,l))
            .collect();

        Some(m)

    }

    pub fn word(&self) -> String {
        self.word.clone()
    }

    pub fn span(&self) -> Span {
        self.span.clone()
    }
}

#[derive(PartialEq, Clone, Copy, Debug, Hash, Eq)]
pub struct Span {
    pos: (usize, usize),
    len: usize,
    dir: SpanDir,
    reverse: bool,
}

impl Span {
    pub fn new(r: usize, c: usize, len: usize, dir: SpanDir) -> Self {
        Self {
            pos: (r, c),
            len,
            dir,
            reverse: false,
        }
    }

    pub fn all(length: usize) -> Vec<Self> {
        let mut spans = Vec::new();
        for dir in [SpanDir::H, SpanDir::V, SpanDir::L, SpanDir::R].iter() {
            let start = match dir {
                SpanDir::L => (0, length - 1),
                _ => (0, 0)
            };
            let mut span = Span::new(start.0, start.1, length, *dir);
            spans.push(span.clone());
            span.reverse();
            spans.push(span);
        }
        spans
    }

    pub fn random_all(length: usize) -> Vec<Self> {
        let mut rng = rand::rng();
        let mut o = Self::all(length);
        o.shuffle(&mut rng);
        o
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn max_row(&self) -> usize {
        match self.dir {
            SpanDir::V => self.pos.0 + self.len - 1,
            SpanDir::L => self.pos.0 + self.len - 1,
            SpanDir::H => self.pos.0,
            SpanDir::R => self.pos.0 + self.len - 1,
        }
    }

    pub fn max_column(&self) -> usize {
        match self.dir {
            SpanDir::V => self.pos.1,
            SpanDir::L => self.pos.1,
            SpanDir::R => self.pos.1 + self.len - 1,
            SpanDir::H => self.pos.1 + self.len - 1,
        }
    }

    pub fn reverse(&mut self) {
        self.reverse = !self.reverse;
    }

    pub fn offset(&mut self, r: usize, c: usize) {
        self.pos.0 += r;
        self.pos.1 += c;
    }

    pub fn span(&self) -> Option<Vec<(usize,usize)>> {
        let (r0,c0) = self.pos;
        if self.dir == SpanDir::L && self.len - 1 > c0 {
            return None;
        }
        let modifier = {|i| match self.dir {
            SpanDir::H => (r0, c0 + i),
            SpanDir::V => (r0 + i, c0),
            SpanDir::R => (r0 + i, c0 + i),
            SpanDir::L => (r0 + i, c0 - i),
        }};
        let mut m: Vec<_> = (0..self.len)
            .map(modifier)
            .collect();

        if self.reverse {
            m.reverse();
        }
        Some(m)
    }

    pub fn between(from:(usize, usize), to: (usize, usize)) -> Option<Self> {
        let (rf, cf) = from;
        let (rt, ct) = to;
        let (ro, co) = (rf.cmp(&rt), cf.cmp(&ct));

        let (pos, dir, reverse, len) = match (ro,co) {
            (Ordering::Less, Ordering::Less) if rt - rf == ct - cf
                => ((rf,cf), SpanDir::R, false, rt - rf + 1),
            (Ordering::Less, Ordering::Equal)
                => ((rf,cf), SpanDir::V, false, rt - rf + 1),
            (Ordering::Less, Ordering::Greater) if rt - rf == cf - ct
                => ((rf,cf), SpanDir::L, false, rt - rf + 1),

            (Ordering::Equal, Ordering::Less)
                => ((rf,cf), SpanDir::H, false, ct - cf + 1),
            (Ordering::Equal, Ordering::Equal)
                => ((rf,cf), SpanDir::H, false, 1),
            (Ordering::Equal, Ordering::Greater)
                => ((rt,ct), SpanDir::H, true, cf - ct + 1),

            (Ordering::Greater, Ordering::Less) if rf - rt == ct - cf
                => ((rt,ct), SpanDir::L, true, rf - rt + 1),
            (Ordering::Greater, Ordering::Equal)
                => ((rt,ct), SpanDir::V, true, rf - rt + 1),
            (Ordering::Greater, Ordering::Greater) if rf - rt == cf - ct
                => ((rt,ct), SpanDir::R, true, rf - rt + 1),

            _ => { return None; }
        };
        Some(Self {
            pos, dir, len, reverse
        })
    }

    pub fn grid_word(&self, grid: &Grid) -> Option<String> {
        let mut word = Vec::new();
        for cell in self.span()? {
            let l = grid.get(cell.0, cell.1)?;
            word.push(l);
        }
        Some(word.iter().collect())
    }

}
