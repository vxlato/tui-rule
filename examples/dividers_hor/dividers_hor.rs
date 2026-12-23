tui_rule::gen_example_code!(
    fn run(
        terminal: &mut DefaultTerminal,
    ) -> io::Result<()> {
        loop {
            terminal.draw(|f| {
                let inner = Padding::new(4, 4, 3, 3);
                let block = Block::bordered()
                    .title_top(
                    crate::add_gradient_fg(
                        "Dividers".raw_spans(),
                        &colorgrad::preset::purples(),
                    )
                    .centered()
                    .bold(),
                );
                let p = 5;
                let rule_1 = Rule::from_set(
                    presets::test_sets::HORIZONTAL,
                )
                .center('+')
                .title(
                    Title::new("Center")
                        .style(Style::new().bold())
                        .centered(),
                )
                .title(
                    Title::new("Left")
                        .style(Style::new().bold())
                        .left(),
                )
                .title(
                    Title::new("Right")
                        .style(Style::new().bold())
                        .right(),
                )
                .divider(
                    Divider::new()
                        .text(create_raw_spans(
                            "<$>",
                        ))
                        .title_indexes(3, 1)
                        .fg_gradient(
                            colorgrad::preset::warm(),
                        ),
                )
                .divider(
                    Divider::new()
                        .text(create_raw_spans(
                            "<$>",
                        ))
                        .title_indexes(1, 2)
                        .fg_gradient(
                            colorgrad::preset::cool(),
                        ),
                )
                .padding_right(p)
                .padding_left(p)
                .centered_vert()
                .right()
                .horizontal()
                .inner(inner);
                let rule_2 = Rule::from_set(
                    presets::test_sets::HORIZONTAL,
                )
                .title(
                    Title::new("Italic Left")
                        .style(Style::new().italic())
                        .left(),
                )
                .title(
                    Title::new("Red Right")
                        .fg_solid(Color::LightRed)
                        .style(
                            Style::new().underlined(),
                        )
                        .right(),
                )
                .title(
                    Title::new("Center")
                        .style(
                            Style::new().underlined(),
                        )
                        .centered(),
                )
                .divider(
                    Divider::new()
                        .text(create_raw_spans(
                            "<=>",
                        ))
                        .title_indexes(2, 3)
                        .fg_gradient(
                            colorgrad::preset::purples(
                            ),
                        ),
                )
                .divider(
                    Divider::new()
                        .text(create_raw_spans(
                            "<=>",
                        ))
                        .style(
                            Style::new().underlined(),
                        )
                        .title_indexes(1, 3)
                        .fg_solid(Color::DarkGray),
                )
                .padding_right(0)
                .bottom()
                .left()
                .inner(inner);
                let rule_3 = Rule::from_set(
                    presets::test_sets::HORIZONTAL,
                )
                .title(
                    Title::new("Blue Right")
                        .fg_solid(Color::LightBlue)
                        .right(),
                )
                .title(
                    Title::new("Greens Left")
                        .fg_gradient(
                            colorgrad::preset::greens(
                            ),
                        )
                        .style(
                            Style::new().crossed_out(),
                        )
                        .left(),
                )
                .top()
                .left()
                .inner(inner);
                f.render_widget(block, f.area());
                f.render_widget(rule_1, f.area());
                f.render_widget(rule_2, f.area());
                f.render_widget(rule_3, f.area());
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
