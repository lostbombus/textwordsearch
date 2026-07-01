use ratatui::{
    self,
    buffer::Buffer,
    layout::{ Rect, Constraint, Layout, Alignment, },
    style::{ Stylize, Style, Color },
    text::{ Span as RatSpan, Line },
    widgets::{ Widget, Paragraph, Block, Borders },
    widgets::canvas::{ Canvas, Circle },
};
use std::collections::HashMap;

use crate::Grid;
use crate::span::Span;


pub struct WSWidget {
    grid: Grid,
    cell_styles: HashMap<(usize,usize), Style>,
}

impl WSWidget {

    pub fn new(grid: Grid) -> Self {
        Self {
            grid,
            cell_styles: HashMap::new(),
        }
    }

    pub fn cell_default(&mut self, cell: (usize,usize)) {
        let style = Style::default();
        self.cell_styles.insert(cell, style);
    }

    pub fn cell_highlight(&mut self, cell: (usize,usize)) {
        let style = Style::default()
            .fg(Color::Black)
            .bg(Color::Green);
        self.cell_styles.insert(cell, style);
    }

    pub fn cell_press(&mut self, cell: (usize,usize)) {
        let style = Style::default()
            .fg(Color::Black)
            .bg(Color::DarkGray);
        self.cell_styles.insert(cell, style);
    }

    pub fn cell_at(&self, area: &Rect, row: u16, column: u16) -> Option<(usize, usize)> {
        let cr = self.cell_regions(area)
            .into_iter()
            .find(|cr| cr.1.contains((column,row).into()))?;
        Some(cr.0)
    }

    pub fn cell_regions(&self, area: &Rect) -> Vec<((usize,usize), Rect)> {
        let mut u = Vec::new();
        let size = self.grid.size();
        let vcs: Vec<_> = (0..size).map(|_| Constraint::Length(1)).collect();
        let hcs: Vec<_> = (0..size).map(|_| Constraint::Length(3)).collect();

        let vchunks = Layout::vertical(vcs.clone()).split(*area);
        for (vchunk, r) in vchunks.iter().zip(0..) {
            let rchunks = Layout::horizontal(hcs.clone()).split(*vchunk);
            for (chunk, c) in rchunks.iter().zip(0..) {
                u.push(((r, c), *chunk));
            }
        }
        u
    }

    pub fn render_grid(&self, area: Rect, buf: &mut Buffer) {
        for (cell, region) in self.cell_regions(&area).iter() {
            let default_style = Style::default();
            let style = self.cell_styles.get(cell).or(Some(&default_style)).unwrap();
            if let Some(c) = self.grid.get(cell.0, cell.1) {
                Paragraph::new(format!("{}", c))
                    .style(*style)
                    .alignment(Alignment::Center)
                    .render(*region, buf);
            }
        }
    }

}

impl Widget for &WSWidget {

    fn render(self, area: Rect, buf: &mut Buffer) {
        self.render_grid(area, buf);
    }

}
