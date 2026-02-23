use crate::action::Action;
use crate::app::Screen;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::time::Duration;

pub fn poll_event(timeout: Duration) -> std::io::Result<Option<Event>> {
    if event::poll(timeout)? {
        Ok(Some(event::read()?))
    } else {
        Ok(None)
    }
}

pub fn key_to_action(key: KeyEvent, screen: &Screen, command_mode: bool) -> Action {
    // Only handle Press events — ignore Release/Repeat to prevent double-toggle
    if key.kind != KeyEventKind::Press {
        return Action::None;
    }

    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Action::Quit;
    }

    if command_mode {
        return match key.code {
            KeyCode::Esc => Action::CommandCancel,
            KeyCode::Enter => Action::CommandSubmit,
            KeyCode::Char(c) if c.is_ascii_digit() => Action::CommandInput(c),
            KeyCode::Backspace => Action::CommandInput('\x08'),
            _ => Action::None,
        };
    }

    match screen {
        Screen::Menu => match key.code {
            KeyCode::Char('q') => Action::Quit,
            KeyCode::Up | KeyCode::Char('k') => Action::NavigateUp,
            KeyCode::Down | KeyCode::Char('j') => Action::NavigateDown,
            KeyCode::Left | KeyCode::Char('h') => Action::NavigateLeft,
            KeyCode::Right | KeyCode::Char('l') => Action::NavigateRight,
            KeyCode::Enter | KeyCode::Char(' ') => Action::Select,
            _ => Action::None,
        },
        Screen::Game => match key.code {
            KeyCode::Char('q') => Action::Back,
            KeyCode::Up | KeyCode::Char('k') => Action::NavigateUp,
            KeyCode::Down | KeyCode::Char('j') => Action::NavigateDown,
            KeyCode::Char(' ') | KeyCode::Enter => Action::ToggleMark,
            KeyCode::Char(':') => Action::EnterCommandMode,
            KeyCode::Tab => Action::SubmitAnswer,
            _ => Action::None,
        },
        Screen::Result => match key.code {
            KeyCode::Char('q') => Action::Back,
            KeyCode::Char('n') => Action::NextPuzzle,
            KeyCode::Enter => Action::Back,
            KeyCode::Up | KeyCode::Char('k') => Action::NavigateUp,
            KeyCode::Down | KeyCode::Char('j') => Action::NavigateDown,
            _ => Action::None,
        },
        Screen::Stats => match key.code {
            KeyCode::Char('q') | KeyCode::Esc | KeyCode::Enter => Action::Back,
            _ => Action::None,
        },
    }
}
