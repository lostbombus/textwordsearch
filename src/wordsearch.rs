use std::collections::HashSet;
use rand::Rng;
use rand::prelude::SliceRandom;
use rand::prelude::IteratorRandom;
use itertools::Itertools;

use crate::grid::Grid;



pub struct WordSearch {
    sorted_words: Vec<String>,
    alphabet: HashSet<char>,
}


impl WordSearch {
    
    pub fn new(words: &[&str]) -> Self {
        let alphabet: HashSet<char> = (b'A'..=b'Z')
            .map(|c| c as char)
            .filter(|c| c.is_alphabetic())
            .collect();
        let sorted_words: Vec<String> = words.iter()
            .sorted_by(|a,b| a.len().cmp(&b.len()))
            .map(|d| d.to_string())
            .collect();
        

        Self {
            sorted_words,
            alphabet,
        }
    }
    fn check_word_collisions(grid: &Grid, wordspan: &[((usize,usize), char)]) -> bool {
        for ((r,c),l) in wordspan.iter() {
            if let Some(g) = grid.get(*r,*c) {
                if *l != g {
                    return false
                }
            }
        }
        true
    }
    fn placement_offsets(grid: &Grid, span: &[(usize,usize)]) -> Vec<(usize,usize)> {
        let mut rs = (0usize,0usize);
        let mut cs = (0usize,0usize);
        for (r,c) in span.iter() {
            if *r < rs.0 {
                rs.0 = *r;
            } else if *r > rs.1 {
                rs.1 = *r;
            }
    
            if *c < cs.0 {
                cs.0 = *c;
            } else if *c > cs.1 {
                cs.1 = *c;
            }
        }
    
        let size = grid.size();
        let r_offset_max = size - (rs.1 - rs.0);
        let c_offset_max = size - (cs.1 - cs.0);
        let mut m = Vec::new();
    
        for r_offset in 0..r_offset_max {
            for c_offset in 0..c_offset_max {
                m.push((r_offset, c_offset));
            }
        }
        m
    }
    fn random_span(length: usize) -> Vec<(usize,usize)> {
        let mut rng = rand::rng();
        let mut m: Vec<_> = match "HVLR".chars().choose(&mut rng).unwrap() {
            'H' => {
                Grid::horizontal_span(length)
            },
            'V' => {
                Grid::vertical_span(length)
            },
            'L' => {
                Grid::diagonal_left_span(length)
            },
            'R' => {
                Grid::diagonal_right_span(length)
            },
            _ => unimplemented!(),
        };
        if (0..=1).choose(&mut rng).unwrap() == 1 {
            m.reverse();
        }
        m
    }
    fn remove_word(grid: &mut Grid, wordspan: &[((usize,usize), char)]) {
        for ((r,c),l) in wordspan.iter() {
            grid.unset(*r,*c);
        }
    }
    fn insert_word(grid: &mut Grid, word: &str) -> Option<Vec<((usize,usize), char)>> {
        let span = Self::random_span(word.len());
        let mut span_offsets = Self::placement_offsets(grid, &span);
        let mut rng = rand::rng();
        span_offsets.shuffle(&mut rng);
        
        for (ro, co) in span_offsets.iter() {
            let wordspan: Vec<_> = span.iter()
                .map(|(r,c)| (r+ro, c+co))
                .zip(word.chars().map(|l| l.to_ascii_uppercase()))
                .collect();
            if Self::check_word_collisions(grid, &wordspan) {
                for ((r,c),l) in &wordspan {
                    grid.set(*r,*c,*l);
                }
                return Some(wordspan);
            }
        }
        None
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

    fn generate_grid_solution(&self, size: usize) -> Result<Grid, String> {
        let mut attempts = 0usize;
        let mut backtracks = 0usize;
        let mut grid = Grid::new(size);
        let mut wordspans: Vec<Vec<((usize,usize), char)>> = Vec::new();
        let mut sorted_words = self.sorted_words.clone();
        let mut mword = sorted_words.pop();
        loop {
            if let Some(ref word) = mword {
                attempts += 1;
                if let Some(wordspan) = Self::insert_word(&mut grid, &word) {
                    // Bug: two words overlapping on multiple letters
                    wordspans.push(wordspan);
                    mword = sorted_words.pop();
                } else {
                    backtracks += 1;
                    if let Some(wordspan) = wordspans.pop() {
                        Self::remove_word(&mut grid, &wordspan);
                        // Bug: removal corrupts overlaps
                        // Improvement: Removed wordspan is now invalid and shouldn't be retried
                        mword = Some(wordspan.iter().map(|(_,l)| *l).collect::<String>());
                    } else {
                        println!("Unable to fit word: {:?}", mword);
                        break;
                    }
                    
                }
            } else {
                break;
            }
        }

        println!("Attempts: {}, Backtracks: {}", attempts, backtracks);

        Ok(grid)
    }
    pub fn generate_grid(&self, size: usize) -> Result<Grid, String> {
        let mut grid = self.generate_grid_solution(size)?;
        Self::fill_random(&mut grid);
        Ok(grid)
    }
    pub fn generate_grid_with_solution(&self, size: usize) -> Result<(Grid,Grid), String> {
        let solution = self.generate_grid_solution(size)?;
        let mut grid = solution.clone();
        Self::fill_random(&mut grid);
        Ok((grid,solution))
        
    }


    

}

