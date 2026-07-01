use std::collections::HashMap;
use rand::prelude::SliceRandom;

use crate::Grid;
use crate::span::{Span, WordSpan};

pub struct WSGen {
    applied_wordspans: Vec<WordSpan>,
    grid: Grid,
    overlaps: HashMap<(usize,usize), usize>,
    word_spans: HashMap<String, Vec<Span>>,
    word: Option<String>,
}

impl WSGen {
    pub fn new(size: usize) -> Self {
        Self {
            applied_wordspans: Vec::new(),
            grid: Grid::new(size),
            overlaps: HashMap::new(),
            word_spans: HashMap::new(),
            word: None,
        }
    }

    pub fn grid(&self) -> Grid {
        self.grid.clone()
    }

    fn wordspan_score(&self, wordspan: &WordSpan) -> Option<usize> {
        let mut score = 0;
        for (r,c,l) in wordspan.wordspan().unwrap().iter() {
            if let Some(g) = self.grid.get(*r,*c) {
                if *l == g {
                    score += 1;
                } else {
                    return None;
                }
            }
        }
        Some(score)
    }

    fn offsets(&self, span: &Span) -> Vec<(usize,usize)> {
        let size = self.grid.size();
        let r_offset_max = size - (span.max_row());
        let c_offset_max = size - (span.max_column());
        let mut m = Vec::new();
    
        for r_offset in 0..r_offset_max {
            for c_offset in 0..c_offset_max {
                m.push((r_offset, c_offset));
            }
        }
        m
    }

    fn random_offsets(&self, span: &Span) -> Vec<(usize, usize)> {
        let mut rng = rand::rng();
        let mut o = self.offsets(span);
        o.shuffle(&mut rng);
        o
    }

    pub fn load_word(&mut self, word: &str) -> Result<(), String> {
            let mut scores_spans: Vec<(usize,Span)> = Span::random_all(word.len()).iter()
                .flat_map(|span_base| {
                    self.random_offsets(span_base).iter()
                        .filter_map(|(ro,co)| {
                            let mut span = *span_base;
                            span.offset(*ro,*co);
                            let ws = WordSpan::new(word.to_string(), &span);
                            let score = self.wordspan_score(&ws)?;
                            Some((score, span))
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            scores_spans.sort_by_key(|a| a.0);
            let spans: Vec<Span> = scores_spans.into_iter()
                .map(|(_,s)| s)
                .collect();
            if spans.is_empty() {
                Err("No possible placements!".to_string())
            } else {
                self.word_spans.insert(word.to_string(), spans);
                self.word = Some(word.to_string());
                Ok(())
            }
    }

    pub fn unload_word(&mut self) -> Result<String, String> {
        if let Some(word) = self.word.clone() {
            self.word_spans.remove(&word);
            self.word = None;
            Ok(word)
        } else {
            Err("No word loaded".to_string())
        }
    }

    pub fn backtrack(&mut self) -> Result<String, String> {
        let word = self.unload_word()?;
        if let Some(wordspan) = self.applied_wordspans.pop() {
            self.word = Some(wordspan.word());
            self.unapply_span(&wordspan.span());
            Ok(word)
        } else {
            Err("Nowhere to backtrack".to_string())
        }
    }

    pub fn apply(&mut self) -> Result<WordSpan, String> {
        if let Some(word) = self.word.clone() {
            if let Some(spans) = self.word_spans.get_mut(&word) {
                if let Some(span) = spans.pop() {
                    let wordspan = WordSpan::new(word.to_string(), &span);
                    self.apply_wordspan(&wordspan);
                    Ok(wordspan)
                } else {
                    Err("apply: No more spans for word!".to_string())
                }
            } else {
                Err("apply: No span for word loaded".to_string())
            }
        } else {
            Err("apply: No word loaded".to_string())
        }
    }

    fn unapply_span(&mut self, span: &Span) {
        for (r,c) in span.span().unwrap().iter() {
            if let Some(n) = self.overlaps.get(&(*r,*c)) {
                if *n > 1 {
                    self.overlaps.insert((*r,*c), n-1);
                } else {
                    self.overlaps.remove(&(*r,*c));
                    self.grid.unset(*r,*c);
                }
            }
        }
    }

    fn apply_wordspan(&mut self, wordspan: &WordSpan) {
        for (r,c,l) in wordspan.wordspan().unwrap() {
            let n = match self.overlaps.get(&(r,c)) {
                Some(n) => n + 1,
                _ => 1,
            };
            self.overlaps.insert((r,c), n);
            self.grid.set(r,c,l);
        }
        self.applied_wordspans.push(wordspan.clone());
    }


}
