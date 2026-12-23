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
                let p = 3;
                let center = Rule::from_set(
                    presets::test_sets::VERTICAL,
                )
                .vertical()
                .center('+')
                .top_padding(p)
                .bottom_padding(p)
                .title(
                    Title::new("Center")
                        .style(Style::new().bold())
                        .centered(),
                )
                .title(
                    Title::new("Top")
                        .style(Style::new().bold())
                        .top(),
                )
                .title(
                    Title::new("Bottom")
                        .style(Style::new().bold())
                        .bottom(),
                )
                .divider(
                    Divider::new()
                        .text(create_raw_spans(
                            "+$+",
                        ))
                        .title_indexes(3, 1)
                        .fg_gradient(
                            colorgrad::preset::warm(),
                        ),
                )
                .divider(
                    Divider::new()
                        .text(create_raw_spans(
                            "+$+",
                        ))
                        .title_indexes(1, 2)
                        .fg_gradient(
                            colorgrad::preset::cool(),
                        ),
                )
                .centered_vert()
                .centered_hor()
                .inner(inner);
                let right = Rule::from_set(
                    presets::test_sets::VERTICAL,
                )
                .vertical()
                .title(
                    Title::new("Italic")
                        .style(
                            Style::new()
                                .italic()
                                .dark_gray(),
                        )
                        .top(),
                )
                .title(
                    Title::new("Red")
                        .fg_solid(Color::LightRed)
                        .style(
                            Style::new().underlined(),
                        )
                        .bottom(),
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
                            "+=+",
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
                            "+=+",
                        ))
                        .style(
                            Style::new().underlined(),
                        )
                        .title_indexes(1, 3)
                        .fg_solid(Color::DarkGray),
                )
                .bottom()
                .right()
                .inner(inner);
                let rule_3 = Rule::from_set(
                    presets::test_sets::VERTICAL,
                )
                .vertical()
                .title(
                    Title::new("Blue")
                        .fg_solid(Color::LightBlue)
                        .bottom(),
                )
                .title(
                    Title::new("Greens")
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
                f.render_widget(center, f.area());
                f.render_widget(right, f.area());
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
