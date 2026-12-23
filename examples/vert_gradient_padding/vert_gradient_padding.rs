tui_rule::gen_example_code!(
    fn run(
        terminal: &mut DefaultTerminal,
    ) -> io::Result<()> {
        loop {
            terminal.draw(|f| {
                let block = Block::bordered();
                let rule = Rule::from_set(
                    presets::test_sets::VERTICAL,
                )
                .vertical()
                .fg_gradient(colorgrad::preset::warm())
                .vertical_padding(2)
                .horizontal_padding(4)
                .right()
                .centered_vert()
                .style(Style::new().bold());
                let rule2 = Rule::from_set(
                    presets::test_sets::VERTICAL,
                )
                .vertical()
                .fg_gradient(
                    colorgrad::preset::warm(),
                );
                f.render_widget(rule, f.area());
                f.render_widget(block, f.area());
                f.render_widget(rule2, f.area());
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
