tui_rule::gen_example_code!(
    fn run(
        terminal: &mut DefaultTerminal,
    ) -> io::Result<()> {
        loop {
            terminal.draw(|f| {
                let block = Block::bordered()
                    .title_top(
                    Line::from(
                        crate::add_gradient_fg(
                            "Presets",
                            &colorgrad::preset::warm()
                        ),
                    )
                    .centered(),
                );
                let inner = Padding::new(4, 4, 2, 2);
                let [hor, vert] = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([
                        Constraint::Percentage(50),
                        Constraint::Percentage(50),
                    ])
                    .split(f.area())
                    .as_ref()
                    .try_into()
                    .unwrap();
                let hor_test = Rule::from_set(
                    presets::test_sets::HORIZONTAL,
                )
                .top()
                .vertical_padding(1)
                .fg_gradient(
                    colorgrad::preset::warm(),
                ).inner(inner);
                let ascii = Rule::from_set(
                    presets::horizontal::ASCII,
                )
                .centered_hor()
                .vertical_padding(1)
                .fg_gradient(
                    colorgrad::preset::warm(),
                ).inner(inner);
                let braille_3_down_hollow = Rule::from_set(
                    presets::horizontal::BRAILLE_3_DOWN_HOLLOW,
                )
                .bottom()
                .vertical_padding(1)
                .fg_gradient(
                    colorgrad::preset::warm(),
                ).inner(inner);
                let vert_test = Rule::from_set(
                    presets::test_sets::VERTICAL,
                )
                .left()
                .vertical()
                .horizontal_padding(2)
                .fg_gradient(
                    colorgrad::preset::warm(),
                ).inner(inner);
                let ascii_vert = Rule::from_set(
                    presets::vertical::ASCII,
                )
                .centered_hor()
                .vertical()
                .horizontal_padding(2)
                .fg_gradient(
                    colorgrad::preset::warm(),
                ).inner(inner);
                let split_vert_straight_cross = Rule::from_set(
                    presets
                    ::borders
                    ::double
                    ::SPLIT_VERT_STRAIGHT_CROSS,
                )
                .right()
                .vertical()
                .horizontal_padding(2)
                .fg_gradient(
                    colorgrad::preset::warm(),
                ).inner(inner);
                let conn = Rule::from_set(
                    presets
                    ::borders
                    ::plain
                    ::SPLIT_VERT_STRAIGHT
                )
                .start('│')
                .vertical()
                .inner(Padding::new(0, 0, 1, 0));
                f.render_widget(hor_test, hor);
                f.render_widget(ascii, hor);
                f.render_widget(braille_3_down_hollow, hor);
                f.render_widget(vert_test, vert);
                f.render_widget(ascii_vert, vert);
                f.render_widget(split_vert_straight_cross, vert);
                f.render_widget(block, f.area());
                f.render_widget(conn, f.area());
            })?;
            let event = event::read()?;
            if let Event::Key(key_event) = event {
                if key_event.kind
                    == KeyEventKind::Press
                {
                    match key_event.code {
                        KeyCode::Char('q') => {
                            break Ok(());
                        }
                        _ => {}
                    }
                }
            }
        }
    }
);
