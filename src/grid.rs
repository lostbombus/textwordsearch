use std::collections::HashMap;


#[derive(Clone)]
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
            s.push(self.map.get(&(row,c)).copied())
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
                if self.map.get(&(r,c)) == None {
                    d.push((r,c));
                }
            }
        }
        d
    }

    pub fn horizontal_span(length: usize) -> Vec<(usize,usize)> {
        let mut h = Vec::new();
        for c in 0..length {
            h.push((0, c));
        }
        h
    }

    pub fn vertical_span(length: usize) -> Vec<(usize,usize)> {
        let mut v = Vec::new();
        for r in 0..length {
            v.push((r,0));
        }
        v
    }

    pub fn diagonal_left_span(length: usize) -> Vec<(usize,usize)> {
        let mut d = Vec::new();
        let mut r = 0;
        let mut c = length - 1;
        while c >= 0 {
            d.push((r,c));
            r = r + 1;
            if c > 0 { c = c - 1; } else { break; }
        }
        d
    }


    pub fn diagonal_right_span(length: usize) -> Vec<(usize,usize)> {
        let mut d = Vec::new();
        let mut r = 0;
        let mut c = 0;
        while r < length {
            d.push((r,c));
            r = r + 1;
            c = c + 1;
        }
        d
    }

}


