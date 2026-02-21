use crossterm::event::Event;
use rand::rngs::StdRng;
use rand::SeedableRng;
use std::time::Duration;

use crate::action::Action;
use crate::event;
use crate::game::difficulty::Difficulty;
use crate::game::scoring::{self, ScoreResult};
use crate::game::state::GameState;
use crate::game::stats::{GameResult, PlayerStats};
use crate::puzzle::generator;
use crate::puzzle::{CompareMode, ContentType, Language};
use crate::tui::Tui;
use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Game,
    Result,
    Stats,
}

#[derive(Default)]
pub struct MenuState {
    pub focus: usize, // 0=mode, 1=difficulty, 2=content_type, 3=language (if Code), 4=actions
    pub mode_idx: usize,
    pub difficulty_idx: usize,
    pub content_type_idx: usize,
    pub language_idx: usize,
    pub action_idx: usize, // 0=Start, 1=Stats, 2=Quit
}

impl MenuState {
    pub fn selected_mode(&self) -> CompareMode {
        CompareMode::ALL[self.mode_idx]
    }

    pub fn selected_difficulty(&self) -> Difficulty {
        Difficulty::ALL[self.difficulty_idx]
    }

    pub fn selected_content_type(&self) -> ContentType {
        ContentType::ALL[self.content_type_idx]
    }

    pub fn selected_language(&self) -> Option<Language> {
        if self.selected_content_type() == ContentType::Code {
            Some(Language::ALL[self.language_idx])
        } else {
            None
        }
    }

    pub fn max_focus(&self) -> usize {
        if self.selected_content_type() == ContentType::Code {
            4
        } else {
            3
        }
    }

    pub fn action_focus(&self) -> usize {
        if self.selected_content_type() == ContentType::Code {
            4
        } else {
            3
        }
    }

    fn max_items(&self) -> usize {
        let af = self.action_focus();
        match self.focus {
            0 => CompareMode::ALL.len(),
            1 => Difficulty::ALL.len(),
            2 => ContentType::ALL.len(),
            3 if af == 4 => Language::ALL.len(), // language row (Code only)
            f if f == af => 3,                   // actions row
            _ => 1,
        }
    }

    fn current_idx(&self) -> usize {
        let af = self.action_focus();
        match self.focus {
            0 => self.mode_idx,
            1 => self.difficulty_idx,
            2 => self.content_type_idx,
            3 if af == 4 => self.language_idx,
            f if f == af => self.action_idx,
            _ => 0,
        }
    }

    fn set_idx(&mut self, idx: usize) {
        let af = self.action_focus();
        match self.focus {
            0 => self.mode_idx = idx,
            1 => self.difficulty_idx = idx,
            2 => self.content_type_idx = idx,
            3 if af == 4 => self.language_idx = idx,
            f if f == af => self.action_idx = idx,
            _ => {}
        }
    }
}

pub struct App {
    pub screen: Screen,
    pub menu: MenuState,
    pub game: Option<GameState>,
    pub score_result: Option<ScoreResult>,
    pub stats: PlayerStats,
    pub should_quit: bool,
    pub command_mode: bool,
    pub command_buf: String,
    pub result_scroll: usize,
    rng: StdRng,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Menu,
            menu: MenuState::default(),
            game: None,
            score_result: None,
            stats: PlayerStats::load(),
            should_quit: false,
            command_mode: false,
            command_buf: String::new(),
            result_scroll: 0,
            rng: StdRng::from_entropy(),
        }
    }

    pub fn run(&mut self, terminal: &mut Tui) -> std::io::Result<()> {
        while !self.should_quit {
            terminal.draw(|f| self.render(f))?;

            if let Some(Event::Key(key)) = event::poll_event(Duration::from_millis(100))? {
                let action = event::key_to_action(key, &self.screen, self.command_mode);
                self.update(action);
            }
        }
        Ok(())
    }

    fn render(&self, f: &mut ratatui::Frame) {
        let area = f.area();
        match self.screen {
            Screen::Menu => ui::menu::render(f, area, &self.menu),
            Screen::Game => {
                if let Some(ref game) = self.game {
                    ui::game_view::render(f, area, game, &self.command_buf, self.command_mode);
                }
            }
            Screen::Result => {
                if let (Some(ref game), Some(ref score)) = (&self.game, &self.score_result) {
                    ui::result_view::render(f, area, game, score, self.result_scroll);
                }
            }
            Screen::Stats => ui::stats_view::render(f, area, &self.stats),
        }
    }

    fn update(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,

            // Menu navigation
            Action::NavigateUp if self.screen == Screen::Menu => {
                if self.menu.focus > 0 {
                    self.menu.focus -= 1;
                    // Skip language row if not Code
                    if self.menu.focus == 3 && self.menu.action_focus() == 3 {
                        self.menu.focus = 2;
                    }
                }
            }
            Action::NavigateDown if self.screen == Screen::Menu => {
                let max = self.menu.max_focus();
                if self.menu.focus < max {
                    self.menu.focus += 1;
                    // Skip language row if not Code
                    if self.menu.focus == 3 && self.menu.action_focus() == 3 {
                        self.menu.focus = 3; // actions row
                    }
                }
            }
            Action::NavigateLeft if self.screen == Screen::Menu => {
                let idx = self.menu.current_idx();
                if idx > 0 {
                    self.menu.set_idx(idx - 1);
                }
            }
            Action::NavigateRight if self.screen == Screen::Menu => {
                let idx = self.menu.current_idx();
                if idx + 1 < self.menu.max_items() {
                    self.menu.set_idx(idx + 1);
                }
            }
            Action::Select if self.screen == Screen::Menu => {
                if self.menu.focus == self.menu.action_focus() {
                    match self.menu.action_idx {
                        0 => self.start_game(),
                        1 => self.screen = Screen::Stats,
                        2 => self.should_quit = true,
                        _ => {}
                    }
                } else {
                    let max = self.menu.max_focus();
                    if self.menu.focus < max {
                        self.menu.focus += 1;
                        // Skip language if not Code
                        if self.menu.focus == 3 && self.menu.action_focus() == 3 {
                            // already at actions
                        }
                    }
                }
            }

            // Game navigation
            Action::NavigateUp if self.screen == Screen::Game => {
                if let Some(ref mut game) = self.game {
                    game.move_cursor_up();
                }
            }
            Action::NavigateDown if self.screen == Screen::Game => {
                if let Some(ref mut game) = self.game {
                    game.move_cursor_down();
                }
            }
            Action::ToggleMark => {
                if let Some(ref mut game) = self.game {
                    game.toggle_mark();
                }
            }
            Action::SubmitAnswer => self.submit_answer(),
            Action::EnterCommandMode => {
                self.command_mode = true;
                self.command_buf.clear();
            }
            Action::CommandInput(c) => {
                if c == '\x08' {
                    self.command_buf.pop();
                } else {
                    self.command_buf.push(c);
                }
            }
            Action::CommandSubmit => {
                if let Ok(line_num) = self.command_buf.parse::<usize>() {
                    if let Some(ref mut game) = self.game {
                        if line_num > 0 {
                            game.goto_line(line_num - 1);
                        }
                    }
                }
                self.command_mode = false;
                self.command_buf.clear();
            }
            Action::CommandCancel => {
                self.command_mode = false;
                self.command_buf.clear();
            }

            // Result screen
            Action::NavigateUp if self.screen == Screen::Result => {
                if self.result_scroll > 0 {
                    self.result_scroll -= 1;
                }
            }
            Action::NavigateDown if self.screen == Screen::Result => {
                self.result_scroll += 1;
            }
            Action::NextPuzzle => self.start_game(),
            Action::Back => {
                self.screen = Screen::Menu;
                self.game = None;
                self.score_result = None;
                self.result_scroll = 0;
            }

            _ => {}
        }

        // Adjust scroll after cursor movement
        if self.screen == Screen::Game {
            if let Some(ref mut game) = self.game {
                game.adjust_scroll(20);
            }
        }
    }

    fn start_game(&mut self) {
        let mode = self.menu.selected_mode();
        let difficulty = self.menu.selected_difficulty();
        let content_type = self.menu.selected_content_type();
        let language = self.menu.selected_language();

        let puzzle =
            generator::generate_puzzle(mode, difficulty, content_type, language, &mut self.rng);
        self.game = Some(GameState::new(puzzle));
        self.score_result = None;
        self.result_scroll = 0;
        self.screen = Screen::Game;
    }

    fn submit_answer(&mut self) {
        let (score_result, mode, difficulty) = {
            let game = match self.game.as_mut() {
                Some(g) => g,
                None => return,
            };
            game.submit();
            let score = scoring::calculate_score(
                &game.puzzle,
                &game.marked_lines,
                game.elapsed_secs,
                self.menu.selected_difficulty(),
            );
            let mode = game.puzzle.mode;
            let difficulty = self.menu.selected_difficulty();
            (score, mode, difficulty)
        };

        self.stats.record_game(&GameResult {
            mode,
            difficulty,
            score: score_result.total_score,
            correct: score_result.correct.len() as u32,
            wrong: score_result.wrong.len() as u32,
            missed: score_result.missed.len() as u32,
            accuracy: score_result.accuracy,
        });
        self.stats.save();

        self.score_result = Some(score_result);
        self.screen = Screen::Result;
    }
}
