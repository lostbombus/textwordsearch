use rand::prelude::IteratorRandom;
use itertools::Itertools;

use crate::grid::Grid;
use crate::wsgen::WSGen;
use crate::span::WordSpan;



pub struct WordSearch {
    words: Vec<String>,
}


impl WordSearch {
    
    pub fn new(words: &[&str]) -> Self {
        let words: Vec<String> = words.iter()
            .map(|d| d.to_string())
            .collect();

        Self {
            words,
        }
    }

    fn fill_random(grid: &mut Grid) {
        let alphabet = (b'A'..=b'Z')
            .map(|c| c as char)
            .filter(|c| c.is_alphabetic());
        let mut rng = rand::rng();
        for (r,c) in grid.unfilled() {
            let l = alphabet.clone().choose(&mut rng).unwrap();
            grid.set(r,c, l);
        }
    }

    fn fill_dots(grid: &mut Grid) {
        for (r,c) in grid.unfilled() {
            grid.set(r,c, '.');
        }

    }

    pub fn generate(&self, size: usize) -> Result<(Grid,Vec<WordSpan>), String> {
        let mut wsg = WSGen::new(size);
        let mut sorted_words: Vec<String> = self.words.clone().into_iter()
            .sorted_by(|a,b| a.len().cmp(&b.len()))
            .collect();
        let mut wordspans = Vec::new();

        while let Some(word) = sorted_words.pop() {
            wsg.load_word(&word)?;
            match wsg.apply() {
                Ok(ws) => { wordspans.push(ws); },
                Err(_) => {
                    let word = wsg.backtrack()?;
                    sorted_words.push(word);
                },
            }
        }

        Ok((wsg.grid(), wordspans))
    }

    pub fn generate_puzzle(&self, size: usize) -> Result<(Grid, Vec<WordSpan>), String> {
        let (mut grid, wordspans) = self.generate(size)?;
        WordSearch::fill_random(&mut grid);
        Ok((grid, wordspans))
    }

    

}

