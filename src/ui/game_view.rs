use crate::game::state::GameState;
use ratatui::{prelude::*, widgets::*};

pub fn render(f: &mut Frame, area: Rect, game: &GameState, command_buf: &str, command_mode: bool) {
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // code panels
            Constraint::Length(1), // status bar
            Constraint::Length(1), // help / command
        ])
        .split(area);

    // Left/Right code panels
    let panels = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(main_chunks[0]);

    render_code_panel(
        f,
        panels[0],
        " Original ",
        &game.puzzle.original,
        game,
        false,
    );
    render_code_panel(
        f,
        panels[1],
        " Modified ",
        &game.puzzle.modified,
        game,
        true,
    );

    // Status bar
    let elapsed = game.start_time.elapsed().as_secs();
    let marked_count = game.marked_lines.len();
    let diff_count = game
        .puzzle
        .differences
        .iter()
        .filter(|d| d.kind.is_real_difference(&game.puzzle.mode))
        .count();

    let status = Line::from(vec![
        Span::styled(" Mode: ", Style::default().fg(Color::DarkGray)),
        Span::styled(game.puzzle.mode.label(), Style::default().fg(Color::Cyan)),
        Span::styled(" | Type: ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            match (&game.puzzle.content_type, &game.puzzle.language) {
                (_, Some(lang)) => format!("Code/{}", lang.label()),
                (ct, None) => ct.label().to_string(),
            },
            Style::default().fg(Color::Cyan),
        ),
        Span::styled(" | Marked: ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("{}", marked_count),
            Style::default().fg(Color::Yellow),
        ),
        Span::styled(
            format!("/{}", diff_count),
            Style::default().fg(Color::DarkGray),
        ),
        Span::styled(" | Time: ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("{}:{:02}", elapsed / 60, elapsed % 60),
            Style::default().fg(Color::Green),
        ),
    ]);
    f.render_widget(Paragraph::new(status), main_chunks[1]);

    // Help / command bar
    if command_mode {
        let cmd = Line::from(vec![
            Span::styled(":", Style::default().fg(Color::Yellow)),
            Span::raw(command_buf),
            Span::styled(
                "_",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::SLOW_BLINK),
            ),
        ]);
        f.render_widget(Paragraph::new(cmd), main_chunks[2]);
    } else {
        let help = Line::from(vec![
            Span::styled(" j/k ", Style::default().fg(Color::Yellow)),
            Span::raw("move  "),
            Span::styled(" Space ", Style::default().fg(Color::Yellow)),
            Span::raw("mark  "),
            Span::styled(" : ", Style::default().fg(Color::Yellow)),
            Span::raw("goto  "),
            Span::styled(" Tab ", Style::default().fg(Color::Yellow)),
            Span::raw("submit  "),
            Span::styled(" q ", Style::default().fg(Color::Yellow)),
            Span::raw("quit"),
        ]);
        f.render_widget(
            Paragraph::new(help).style(Style::default().fg(Color::DarkGray)),
            main_chunks[2],
        );
    }
}

fn render_code_panel(
    f: &mut Frame,
    area: Rect,
    title: &str,
    lines: &[String],
    game: &GameState,
    _is_modified: bool,
) {
    let block = Block::default()
        .title(Span::styled(
            title,
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let visible_height = inner.height as usize;
    let line_num_width = format!("{}", lines.len()).len();

    let mut text_lines: Vec<Line> = Vec::new();
    for i in game.scroll_offset..game.scroll_offset + visible_height {
        if i >= lines.len() {
            text_lines.push(Line::from(Span::raw("~")));
            continue;
        }

        let is_cursor = i == game.cursor_line;
        let is_marked = game.marked_lines.contains(&i);

        let line_num = Span::styled(
            format!("{:>width$} ", i + 1, width = line_num_width),
            Style::default().fg(Color::DarkGray),
        );

        let content = &lines[i];
        let content_style = if is_marked {
            Style::default().fg(Color::Black).bg(Color::Yellow)
        } else if is_cursor {
            Style::default().bg(Color::Rgb(40, 40, 60))
        } else {
            Style::default().fg(Color::White)
        };

        let mark_indicator = if is_marked {
            Span::styled(
                "* ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Span::raw("  ")
        };

        text_lines.push(Line::from(vec![
            line_num,
            mark_indicator,
            Span::styled(content.clone(), content_style),
        ]));
    }

    let paragraph = Paragraph::new(text_lines);
    f.render_widget(paragraph, inner);
}
