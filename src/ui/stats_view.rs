use crate::game::stats::PlayerStats;
use ratatui::{prelude::*, widgets::*};

pub fn render(f: &mut Frame, area: Rect, stats: &PlayerStats) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // title
            Constraint::Length(8), // overview
            Constraint::Length(6), // by mode
            Constraint::Length(6), // by difficulty
            Constraint::Min(0),    // spacer
            Constraint::Length(1), // help
        ])
        .margin(1)
        .split(area);

    // Title
    let title = Paragraph::new(Line::from(Span::styled(
        "  Player Statistics",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )));
    f.render_widget(title, chunks[0]);

    // Overview
    let overview = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("  Total Games:    ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", stats.total_games),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Total Score:    ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", stats.total_score),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Average Score:  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{:.1}", stats.average_score()),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Best Score:     ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", stats.best_score),
                Style::default().fg(Color::Green),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Accuracy:       ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{:.1}%", stats.overall_accuracy() * 100.0),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Best Accuracy:  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{:.1}%", stats.best_accuracy * 100.0),
                Style::default().fg(Color::Green),
            ),
        ]),
    ])
    .block(
        Block::default()
            .title(Span::styled(" Overview ", Style::default().fg(Color::Cyan)))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    f.render_widget(overview, chunks[1]);

    // By Mode
    let by_mode = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("  Exact:     ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", stats.games_by_mode.exact),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Semantic:  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", stats.games_by_mode.semantic),
                Style::default().fg(Color::White),
            ),
        ]),
    ])
    .block(
        Block::default()
            .title(Span::styled(
                " Games by Mode ",
                Style::default().fg(Color::Cyan),
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    f.render_widget(by_mode, chunks[2]);

    // By Difficulty
    let by_diff = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("  Easy:    ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", stats.games_by_difficulty.easy),
                Style::default().fg(Color::Green),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Medium:  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", stats.games_by_difficulty.medium),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(vec![
            Span::styled("  Hard:    ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", stats.games_by_difficulty.hard),
                Style::default().fg(Color::Red),
            ),
        ]),
    ])
    .block(
        Block::default()
            .title(Span::styled(
                " Games by Difficulty ",
                Style::default().fg(Color::Cyan),
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    f.render_widget(by_diff, chunks[3]);

    // Help
    let help = Paragraph::new(Line::from(vec![
        Span::styled(" q/Enter ", Style::default().fg(Color::Yellow)),
        Span::raw("back to menu"),
    ]))
    .style(Style::default().fg(Color::DarkGray));
    f.render_widget(help, chunks[5]);
}
