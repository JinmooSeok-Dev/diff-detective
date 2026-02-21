use crate::puzzle::Puzzle;
use std::collections::HashSet;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    Playing,
    Submitted,
}

pub struct GameState {
    pub puzzle: Puzzle,
    pub cursor_line: usize,
    pub scroll_offset: usize,
    pub marked_lines: HashSet<usize>,
    pub start_time: Instant,
    pub phase: GamePhase,
    pub elapsed_secs: u64,
}

impl GameState {
    pub fn new(puzzle: Puzzle) -> Self {
        Self {
            puzzle,
            cursor_line: 0,
            scroll_offset: 0,
            marked_lines: HashSet::new(),
            start_time: Instant::now(),
            phase: GamePhase::Playing,
            elapsed_secs: 0,
        }
    }

    pub fn total_lines(&self) -> usize {
        self.puzzle.original.len().max(self.puzzle.modified.len())
    }

    pub fn toggle_mark(&mut self) {
        if self.phase != GamePhase::Playing {
            return;
        }
        if self.marked_lines.contains(&self.cursor_line) {
            self.marked_lines.remove(&self.cursor_line);
        } else {
            self.marked_lines.insert(self.cursor_line);
        }
    }

    pub fn submit(&mut self) {
        self.phase = GamePhase::Submitted;
        self.elapsed_secs = self.start_time.elapsed().as_secs();
    }

    pub fn move_cursor_up(&mut self) {
        if self.cursor_line > 0 {
            self.cursor_line -= 1;
        }
    }

    pub fn move_cursor_down(&mut self) {
        if self.cursor_line + 1 < self.total_lines() {
            self.cursor_line += 1;
        }
    }

    pub fn goto_line(&mut self, line: usize) {
        if line < self.total_lines() {
            self.cursor_line = line;
        }
    }

    pub fn adjust_scroll(&mut self, visible_height: usize) {
        if self.cursor_line < self.scroll_offset {
            self.scroll_offset = self.cursor_line;
        } else if self.cursor_line >= self.scroll_offset + visible_height {
            self.scroll_offset = self.cursor_line - visible_height + 1;
        }
    }
}
