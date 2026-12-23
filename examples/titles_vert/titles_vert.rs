tui_rule::gen_example_code!(
    fn run(
        terminal: &mut DefaultTerminal,
    ) -> io::Result<()> {
        let inn = Padding {
            left: 5,
            right: 5,
            top: 4,
            bottom: 4,
        };
        let block = Block::bordered().title_top(
            crate::add_gradient_fg(
                "Vertical titles".raw_spans(),
                &colorgrad::preset::purples(),
            )
            .bold()
            .centered(),
        );
        let rule_1 = Rule::from_set(
            presets::test_sets::VERTICAL,
        )
        .vertical()
        .title(
            Title::new("Bg Cividis")
                .style(Style::new().bold())
                .centered()
                .bg_gradient(
                    colorgrad::preset::cividis(),
                ),
        )
        .centered_hor()
        .inner(inn);
        let rule_2 = Rule::from_set(
            presets::test_sets::VERTICAL,
        )
        .vertical()
        .title(
            Title::new("Red Under")
                .fg_solid(Color::LightRed)
                .style(Style::new().underlined())
                .top(),
        )
        .right()
        .inner(inn);
        let rule_3 = Rule::from_set(
            presets::test_sets::VERTICAL,
        )
        .vertical()
        .title(
            Title::new("Greens Strike")
                .fg_gradient(
                    colorgrad::preset::greens(),
                )
                .style(Style::new().crossed_out())
                .top(),
        )
        .left()
        .inner(inn);
        loop {
            terminal.draw(|f| {
                f.render_widget(&block, f.area());
                f.render_widget(&rule_2, f.area());
                f.render_widget(&rule_1, f.area());
                f.render_widget(&rule_3, f.area());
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
