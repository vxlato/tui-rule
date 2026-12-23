tui_rule::gen_example_code!(
    fn run(
        terminal: &mut DefaultTerminal,
    ) -> io::Result<()> {
        loop {
            terminal.draw(|f| {
                let inn = Padding::new(5, 5, 4, 4);
                let block = Block::bordered()
                    .title_top(
                    Line::from(
                        crate::add_gradient_fg(
                            create_raw_spans(
                                "Horizontal titles",
                            ),
                            &colorgrad::preset::purples(),
                        ),
                    )
                    .bold()
                    .centered(),
                );
                let rule_1 = Rule::from_set(
                    presets::test_sets::HORIZONTAL,
                )
                .title(
                    Title::new("Bold Rainbow Center")
                        .fg_gradient(
                            colorgrad::preset::rainbow(
                            ),
                        )
                        .style(Style::new().bold())
                        .centered(),
                )
                .title(
                    Title::new("Plain Bg Cividis")
                        .style(Style::new().bold())
                        .left()
                        .bg_gradient(
                            colorgrad::preset::cividis(
                            ),
                        ),
                )
                .title(
                    Title::new("Black Bg White Bold")
                        .style(Style::new().bold())
                        .fg_solid(Color::Black)
                        .right()
                        .bg_solid(Color::White),
                )
                .centered_vert()
                .inner(inn);
                let rule_2 = Rule::from_set(
                    presets::test_sets::HORIZONTAL,
                )
                .title(
                    Title::new("Cool Italic Right")
                        .fg_gradient(
                            colorgrad::preset::cool(),
                        )
                        .style(Style::new().italic())
                        .right(),
                )
                .title(
                    Title::new("Red Underlined Left")
                        .fg_solid(
                            Color::LightRed.into(),
                        )
                        .style(
                            Style::new().underlined(),
                        )
                        .left(),
                )
                .bottom()
                .inner(inn);
                let rule_3 = Rule::from_set(
                    presets::test_sets::HORIZONTAL,
                )
                .title(
                    Title::new("Blue Right")
                        .fg_solid(
                            Color::LightBlue.into(),
                        )
                        .right(),
                )
                .title(
                    Title::new(
                        "Greens Strikethrough Left",
                    )
                    .fg_gradient(
                        colorgrad::preset::greens(),
                    )
                    .style(Style::new().crossed_out())
                    .left(),
                )
                .top()
                .inner(inn);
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
