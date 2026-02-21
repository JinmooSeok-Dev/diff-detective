use crate::app::MenuState;
use crate::puzzle::ContentType;
use ratatui::{prelude::*, widgets::*};

pub fn render(f: &mut Frame, area: Rect, menu: &MenuState) {
    let show_language = menu.selected_content_type() == ContentType::Code;
    let af = menu.action_focus();

    let constraints = if show_language {
        vec![
            Constraint::Length(6), // title
            Constraint::Length(3), // mode
            Constraint::Length(3), // difficulty
            Constraint::Length(3), // content type
            Constraint::Length(5), // language
            Constraint::Length(3), // actions
            Constraint::Min(0),    // help
        ]
    } else {
        vec![
            Constraint::Length(6), // title
            Constraint::Length(3), // mode
            Constraint::Length(3), // difficulty
            Constraint::Length(3), // content type
            Constraint::Length(3), // actions
            Constraint::Min(0),    // help
        ]
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .margin(2)
        .split(area);

    // Title
    let title = Paragraph::new(vec![
        Line::from(""),
        Line::from(Span::styled(
            "  DIFF DETECTIVE",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "  Find the differences!",
            Style::default().fg(Color::DarkGray),
        )),
    ])
    .block(Block::default().borders(Borders::NONE));
    f.render_widget(title, chunks[0]);

    // Mode selection
    let mode_items: Vec<Span> = crate::puzzle::CompareMode::ALL
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let style = if i == menu.mode_idx {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            Span::styled(format!(" {} ", m.label()), style)
        })
        .collect();
    let mode_widget =
        Paragraph::new(Line::from(mode_items)).block(focused_block("Mode", menu.focus == 0));
    f.render_widget(mode_widget, chunks[1]);

    // Difficulty selection
    let diff_items: Vec<Span> = crate::game::difficulty::Difficulty::ALL
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let style = if i == menu.difficulty_idx {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            Span::styled(format!(" {} ", d.label()), style)
        })
        .collect();
    let diff_widget =
        Paragraph::new(Line::from(diff_items)).block(focused_block("Difficulty", menu.focus == 1));
    f.render_widget(diff_widget, chunks[2]);

    // Content Type selection
    let ct_items: Vec<Span> = ContentType::ALL
        .iter()
        .enumerate()
        .map(|(i, ct)| {
            let style = if i == menu.content_type_idx {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            Span::styled(format!(" {} ", ct.label()), style)
        })
        .collect();
    let ct_widget =
        Paragraph::new(Line::from(ct_items)).block(focused_block("Content", menu.focus == 2));
    f.render_widget(ct_widget, chunks[3]);

    // Language selection (only for Code)
    let (action_chunk_idx, help_chunk_idx) = if show_language {
        let lang_items: Vec<Span> = crate::puzzle::Language::ALL
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let style = if i == menu.language_idx {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };
                Span::styled(format!(" {} ", l.label()), style)
            })
            .collect();
        let lang_widget = Paragraph::new(Line::from(lang_items))
            .block(focused_block("Language", menu.focus == 3));
        f.render_widget(lang_widget, chunks[4]);
        (5, 6)
    } else {
        (4, 5)
    };

    // Action buttons
    let actions: Vec<Span> = ["Start", "Stats", "Quit"]
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let style = if menu.focus == af && menu.action_idx == i {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            Span::styled(format!("  {}  ", label), style)
        })
        .collect();
    let action_widget = Paragraph::new(Line::from(actions)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(if menu.focus == af {
                Style::default().fg(Color::Cyan)
            } else {
                Style::default().fg(Color::DarkGray)
            }),
    );
    f.render_widget(action_widget, chunks[action_chunk_idx]);

    // Help
    if help_chunk_idx < chunks.len() {
        let help = Paragraph::new(Line::from(vec![
            Span::styled(" j/k ", Style::default().fg(Color::Yellow)),
            Span::raw("navigate  "),
            Span::styled(" h/l ", Style::default().fg(Color::Yellow)),
            Span::raw("select  "),
            Span::styled(" Enter ", Style::default().fg(Color::Yellow)),
            Span::raw("confirm  "),
            Span::styled(" q ", Style::default().fg(Color::Yellow)),
            Span::raw("quit"),
        ]))
        .style(Style::default().fg(Color::DarkGray));
        f.render_widget(help, chunks[help_chunk_idx]);
    }
}

fn focused_block(label: &str, focused: bool) -> Block<'_> {
    let title_style = if focused {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    Block::default()
        .title(Span::styled(format!(" {} ", label), title_style))
        .borders(Borders::ALL)
        .border_style(border_style)
}
