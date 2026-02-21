use crate::game::scoring::ScoreResult;
use crate::game::state::GameState;
use ratatui::{prelude::*, widgets::*};

pub fn render(f: &mut Frame, area: Rect, game: &GameState, score: &ScoreResult, scroll: usize) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // title
            Constraint::Length(5), // score summary
            Constraint::Min(0),    // details
            Constraint::Length(1), // help
        ])
        .margin(1)
        .split(area);

    // Title
    let grade = if score.accuracy >= 1.0 {
        Span::styled(
            " PERFECT! ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    } else if score.accuracy >= 0.7 {
        Span::styled(
            " GOOD ",
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " TRY AGAIN ",
            Style::default()
                .fg(Color::White)
                .bg(Color::Red)
                .add_modifier(Modifier::BOLD),
        )
    };
    let title = Paragraph::new(Line::from(vec![Span::raw("  "), grade]))
        .block(Block::default().borders(Borders::NONE));
    f.render_widget(title, chunks[0]);

    // Score summary
    let summary = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("  Score: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", score.total_score),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "  (base: {} + time: {})",
                    score.base_score, score.time_bonus
                ),
                Style::default().fg(Color::DarkGray),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Accuracy: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{:.0}%", score.accuracy * 100.0),
                Style::default().fg(Color::Yellow),
            ),
            Span::styled(
                format!(
                    "  |  Correct: {}  Wrong: {}  Missed: {}",
                    score.correct.len(),
                    score.wrong.len(),
                    score.missed.len()
                ),
                Style::default().fg(Color::DarkGray),
            ),
        ]),
        Line::from(vec![Span::styled(
            format!(
                "  Time: {}:{:02}",
                game.elapsed_secs / 60,
                game.elapsed_secs % 60
            ),
            Style::default().fg(Color::DarkGray),
        )]),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    f.render_widget(summary, chunks[1]);

    // Detailed diff list
    let mut items: Vec<Line> = Vec::new();
    for diff in &game.puzzle.differences {
        let is_correct = score.correct.contains(&diff.line);
        let _is_missed = score.missed.contains(&diff.line);
        let is_real = diff.kind.is_real_difference(&game.puzzle.mode);

        let marker = if !is_real {
            Span::styled(
                " TRAP ",
                Style::default().fg(Color::Black).bg(Color::Magenta),
            )
        } else if is_correct {
            Span::styled("  OK  ", Style::default().fg(Color::Black).bg(Color::Green))
        } else {
            Span::styled(" MISS ", Style::default().fg(Color::White).bg(Color::Red))
        };

        items.push(Line::from(vec![
            Span::raw("  "),
            marker,
            Span::styled(
                format!(" Line {} ", diff.line + 1),
                Style::default().fg(Color::Yellow),
            ),
            Span::styled(&diff.explanation, Style::default().fg(Color::White)),
        ]));

        // Show original vs modified
        let orig = game
            .puzzle
            .original
            .get(diff.line)
            .map(|s| s.as_str())
            .unwrap_or("");
        let modif = game
            .puzzle
            .modified
            .get(diff.line)
            .map(|s| s.as_str())
            .unwrap_or("");
        items.push(Line::from(vec![
            Span::styled("         - ", Style::default().fg(Color::Red)),
            Span::styled(orig, Style::default().fg(Color::Red)),
        ]));
        items.push(Line::from(vec![
            Span::styled("         + ", Style::default().fg(Color::Green)),
            Span::styled(modif, Style::default().fg(Color::Green)),
        ]));
        items.push(Line::from(""));
    }

    // Wrong marks (false positives)
    for &line in &score.wrong {
        items.push(Line::from(vec![
            Span::raw("  "),
            Span::styled(" WRONG ", Style::default().fg(Color::White).bg(Color::Red)),
            Span::styled(
                format!(" Line {} ", line + 1),
                Style::default().fg(Color::Yellow),
            ),
            Span::styled("No difference here", Style::default().fg(Color::DarkGray)),
        ]));
        items.push(Line::from(""));
    }

    let visible_height = chunks[2].height as usize;
    let display_items: Vec<Line> = items
        .into_iter()
        .skip(scroll)
        .take(visible_height)
        .collect();

    let details = Paragraph::new(display_items).block(
        Block::default()
            .title(Span::styled(" Details ", Style::default().fg(Color::Cyan)))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    f.render_widget(details, chunks[2]);

    // Help
    let help = Paragraph::new(Line::from(vec![
        Span::styled(" n ", Style::default().fg(Color::Yellow)),
        Span::raw("next puzzle  "),
        Span::styled(" Enter/q ", Style::default().fg(Color::Yellow)),
        Span::raw("menu  "),
        Span::styled(" j/k ", Style::default().fg(Color::Yellow)),
        Span::raw("scroll"),
    ]))
    .style(Style::default().fg(Color::DarkGray));
    f.render_widget(help, chunks[3]);
}
