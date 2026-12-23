tui_rule::gen_example_code!(
    fn run(
        terminal: &mut DefaultTerminal,
    ) -> io::Result<()> {
        loop {
            terminal.draw(|f| {
                let block = Block::bordered();
                let center = Rule::from_set(
                    presets::test_sets::HORIZONTAL,
                )
                .fg_gradient(colorgrad::preset::warm())
                .horizontal_padding(4)
                .title(
                    Title::new("Warm")
                        .fg_gradient(
                            colorgrad::preset::warm(),
                        )
                        .style(Style::new().bold())
                        .centered(),
                )
                .right()
                .centered_vert()
                .style(Style::new().bold());
                let top = Rule::from_set(
                    presets::test_sets::HORIZONTAL,
                )
                .top_padding(2)
                .horizontal_padding(8)
                .top()
                .title(
                    Title::new("Spectral").centered(),
                )
                .fg_gradient(
                    colorgrad::preset::spectral(),
                );
                f.render_widget(center, f.area());
                f.render_widget(block, f.area());
                f.render_widget(top, f.area());
            })?;
            let event = event::read()?;

            if let Event::Key(key_event) = event {
                if key_event.kind
                    == KeyEventKind::Press
                {
                    if let KeyCode::Char('q') =
                        key_event.code
                    {
                        break Ok(());
                    }
                }
            }
        }
    }
);
