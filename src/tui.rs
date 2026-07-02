use color_eyre::{
    self,
    eyre::{ WrapErr},
    Result,
};
use ratatui::{
    self,
    DefaultTerminal,
    Frame,
    layout::{ Layout, Rect, Constraint },
    text::{ Text, Line,  Span as RatSpan},
    widgets::{ Paragraph, Wrap },
    style::{ Style },
};
use crossterm:: {
    self,
    event::{ KeyEvent, KeyCode, KeyModifiers, MouseEvent },
};
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crate::events::{
    Event,
    EventHandler
};
use std::io;
use std::collections::HashSet;
use crate::wswidget::WSWidget;
use crate::grid::Grid;
use crate::span::Span;
use crate::span::WordSpan;


pub fn run(puzzle: Grid, solution: Vec<WordSpan>) -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    crossterm::execute!(io::stdout(), EnableMouseCapture)?;
    let tui_result = Tui::new(puzzle, solution).run(&mut terminal);
    crossterm::execute!(io::stdout(), DisableMouseCapture)?;
    ratatui::restore();
    tui_result
}

pub struct Tui {
    exit: bool,
    event_handler: EventHandler,
    wswidget: WSWidget,
    grid_area: Option<Rect>,
    selected: Option<(usize,usize)>,
    solution: Vec<WordSpan>,
    solved: HashSet<WordSpan>
}


impl Tui {
    pub fn new(puzzle: Grid, solution: Vec<WordSpan>) -> Self {
        Self {
            exit: false,
            event_handler: EventHandler::new(200),
            wswidget: WSWidget::new(puzzle),
            grid_area: None,
            selected: None,
            solution,
            solved: HashSet::new(),
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.update(frame))?;
            let _ = self.handle_events().wrap_err("handle events failed");
        }
        Ok(())
    }

    fn update(&mut self, frame: &mut Frame) {
        self.grid_area = Some(frame.area());
        self.set_grid_styles();
        self.draw(frame);
    } 

    fn exit(&mut self) {
        self.exit = true;
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') if key_event.modifiers == KeyModifiers::CONTROL
                => self.exit(),
            _ => {},
        }
    }

    fn set_grid_styles(&mut self) {
        
        for ws in &self.solved {
            for cell in ws.span().span().unwrap() {
                self.wswidget.cell_highlight(cell);
            }
        }

    }

    fn handle_mouse_event(&mut self, mouse_event: MouseEvent) {
        if let Some(area) = self.grid_area {
            let mcell = self.wswidget.cell_at(area, mouse_event.row, mouse_event.column);
            let mselected = self.selected;
            match (mcell, mselected) {
                (Some(cell), Some(selected)) => {
                    if mouse_event.kind.is_up() {
                        if let Some(span) = Span::between(selected, cell) {
                            self.selected = None;
                            self.wswidget.cell_default(selected);
                            if let Some(wordspan) = self.solution.iter()
                                .find(|ws| ws.span() == span)
                            {
                                self.solved.insert(wordspan.clone());
                            }
                        } else {
                            self.wswidget.cell_default(selected);
                            self.selected = None;
                        }
                    } else if mouse_event.kind.is_down() {
                        self.wswidget.cell_default(selected);
                        self.wswidget.cell_highlight(cell);
                        self.selected = Some(cell);
                    }
                },
                (Some(cell), None) => {
                    if mouse_event.kind.is_up() {
                        self.wswidget.cell_default(cell);
                    } else if mouse_event.kind.is_down() {
                        self.wswidget.cell_highlight(cell);
                        self.selected = Some(cell);
                    }
                },
                (None, Some(_) | None) => {

                },
            }
        }
    }


    fn handle_events(&mut self) -> Result<()> {
        match self.event_handler.next()? {
            Event::Key(k) => {
                self.handle_key_event(k);
                Ok(())
            },
            Event::Mouse(m) => {
                self.handle_mouse_event(m);
                Ok(())
            },
            _ => Ok(()),
        }
    }

    fn layout() -> Layout {
        let constraints = [
            Constraint::Fill(1),
            Constraint::Fill(1)
        ];
        Layout::vertical(constraints)
    }

    fn draw_words(&self, frame: &mut Frame, area: Rect) {
        let mut w = Vec::new();
        for ws in &self.solution {
            let u = format!(" {} ", ws.word());
            let u = if self.solved.contains(ws) {
                RatSpan::styled(u, Style::new().black().on_green())
            } else {
                RatSpan::raw(u)
            };
            w.push(u);
        }
        let w = Text::from(Line::from(w));
        frame.render_widget(Paragraph::new(w).wrap(Wrap { trim: true }), area);
    }

    fn draw(&self, frame: &mut Frame) {
        let layout = Self::layout();
        let chunks = layout.split(frame.area());
        frame.render_widget(&self.wswidget, chunks[0]);
        self.draw_words(frame, chunks[1]);
    }
    
}


