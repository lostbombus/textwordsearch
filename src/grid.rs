use std::collections::HashMap;


#[derive(Debug, Clone)]
pub struct Grid {
    size: usize,
    map: HashMap<(usize,usize), char>
}


impl Grid {
    pub fn new(size: usize) -> Self {
        Self {
            size,
            map: HashMap::new()
        }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn get(&self, row: usize, column: usize) -> Option<char> {
        self.map.get(&(row,column)).copied()
    }

    pub fn set(&mut self, row: usize, column: usize, letter: char) -> bool {
        if row >= self.size || column >= self.size {
            return false;
        }
        self.map.insert((row,column), letter);
        true
    }

    pub fn unset(&mut self, row: usize, column: usize) {
        self.map.remove(&(row,column));
    }

    pub fn row(&self, row: usize) -> Vec<Option<char>> {
        let mut s = Vec::new();
        for c in 0..self.size {
            s.push(self.map.get(&(row,c)).copied());
        }
        s
    }

    pub fn grid(&self) -> Vec<Vec<Option<char>>> {
        let mut s = Vec::new();
        for r in 0..self.size {
            s.push(self.row(r));
        }
        s
    }

    pub fn unfilled(&self) -> Vec<(usize,usize)> {
        let mut d = Vec::new();
        for r in 0..self.size {
            for c in 0..self.size {
                if !self.map.contains_key(&(r,c)) {
                    d.push((r,c));
                }
            }
        }
        d
    }

}


