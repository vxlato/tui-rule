#[cfg(test)]
mod tests {
    use crate::Rule;
    use ratatui::{
        buffer::Buffer, layout::Rect, prelude::Widget,
        text::Line, widgets::Block,
    };

    #[test]
    pub fn test_hr() {
        use super::super::presets::test_sets::HORIZONTAL;
        let mut buffer = Buffer::empty(Rect::new(
            0, 0, 49, 19,
        ));
        Block::bordered()
            .title_top(
                Line::raw("Horizontal Rule")
                    .centered(),
            )
            .title_bottom(
                Line::raw(
                    " Vertical Alignment: Center ",
                )
                .centered(),
            )
            .render(
                buffer.area,
                &mut buffer,
            );
        Rule::from_set(HORIZONTAL)
            .horizontal_padding(1)
            .centered_vert()
            .horizontal()
            .render(
                buffer.area,
                &mut buffer,
            );
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
                "┌────────────────Horizontal Rule────────────────┐",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│ +─────────────────────+─────────────────────+ │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "└───────── Vertical Alignment: Center ──────────┘",
            ]);
        assert_eq!(buffer, expected);
        buffer = Buffer::empty(Rect::new(
            0, 0, 49, 19,
        ));
        Block::bordered()
            .title_top(
                Line::raw("Horizontal Rule")
                    .centered(),
            )
            .title_bottom(
                Line::raw(" Vertical Alignment: Top ")
                    .centered(),
            )
            .render(
                buffer.area,
                &mut buffer,
            );
        Rule::from_set(HORIZONTAL)
            .horizontal_padding(1)
            .top()
            .horizontal()
            .render(
                buffer.area,
                &mut buffer,
            );
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
                "┌────────────────Horizontal Rule────────────────┐",
                "│ +─────────────────────+─────────────────────+ │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "└─────────── Vertical Alignment: Top ───────────┘",
            ]);
        assert_eq!(buffer, expected);
        buffer = Buffer::empty(Rect::new(
            0, 0, 49, 19,
        ));
        Block::bordered()
            .title_top(
                Line::raw("Horizontal Rule")
                    .centered(),
            )
            .title_bottom(
                Line::raw(
                    " Vertical Alignment: Bottom ",
                )
                .centered(),
            )
            .render(
                buffer.area,
                &mut buffer,
            );
        Rule::from_set(HORIZONTAL)
            .horizontal_padding(1)
            .bottom()
            .horizontal()
            .render(
                buffer.area,
                &mut buffer,
            );
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
                "┌────────────────Horizontal Rule────────────────┐",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│                                               │",
                "│ +─────────────────────+─────────────────────+ │",
                "└───────── Vertical Alignment: Bottom ──────────┘",
            ]);
        assert_eq!(buffer, expected);
    }
    #[test]
    pub fn test_vr() {
        use super::super::presets::test_sets::VERTICAL;
        let mut buffer = Buffer::empty(Rect::new(
            0, 0, 49, 19,
        ));
        Block::bordered()
            .title_top(
                Line::raw("Vertical Rule").centered(),
            )
            .title_bottom(
                Line::raw(
                    " Horizontal Alignment: Center ",
                )
                .centered(),
            )
            .render(
                buffer.area,
                &mut buffer,
            );
        Rule::from_set(VERTICAL)
            .vertical()
            .vertical_padding(1)
            .centered_hor()
            .render(
                buffer.area,
                &mut buffer,
            );
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "┌─────────────────Vertical Rule─────────────────┐",
            "│                                               │",
            "│                       +                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       +                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       │                       │",
            "│                       +                       │",
            "│                                               │",
            "└──────── Horizontal Alignment: Center ─────────┘",
        ]);
        assert_eq!(buffer, expected);
        buffer = Buffer::empty(Rect::new(
            0, 0, 49, 19,
        ));
        Block::bordered()
            .title_top(
                Line::raw("Vertical Rule").centered(),
            )
            .title_bottom(
                Line::raw(
                    " Horizontal Alignment: Left ",
                )
                .centered(),
            )
            .render(
                buffer.area,
                &mut buffer,
            );
        Rule::from_set(VERTICAL)
            .vertical()
            .vertical_padding(1)
            .left()
            .render(
                buffer.area,
                &mut buffer,
            );
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "┌─────────────────Vertical Rule─────────────────┐",
            "│                                               │",
            "│+                                              │",
            "││                                              │",
            "││                                              │",
            "││                                              │",
            "││                                              │",
            "││                                              │",
            "││                                              │",
            "│+                                              │",
            "││                                              │",
            "││                                              │",
            "││                                              │",
            "││                                              │",
            "││                                              │",
            "││                                              │",
            "│+                                              │",
            "│                                               │",
            "└───────── Horizontal Alignment: Left ──────────┘",
        ]);
        assert_eq!(buffer, expected);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "┌─────────────────Vertical Rule─────────────────┐",
            "│                                               │",
            "│                                              +│",
            "│                                              ││",
            "│                                              ││",
            "│                                              ││",
            "│                                              ││",
            "│                                              ││",
            "│                                              ││",
            "│                                              +│",
            "│                                              ││",
            "│                                              ││",
            "│                                              ││",
            "│                                              ││",
            "│                                              ││",
            "│                                              ││",
            "│                                              +│",
            "│                                               │",
            "└───────── Horizontal Alignment: Right ─────────┘",
        ]);
        buffer = Buffer::empty(Rect::new(
            0, 0, 49, 19,
        ));
        Block::bordered()
            .title_top(
                Line::raw("Vertical Rule").centered(),
            )
            .title_bottom(
                Line::raw(
                    " Horizontal Alignment: Right ",
                )
                .centered(),
            )
            .render(
                buffer.area,
                &mut buffer,
            );
        Rule::new()
            .set(VERTICAL)
            .vertical()
            .vertical_padding(1)
            .main_symbol('│')
            .right()
            .render(
                buffer.area,
                &mut buffer,
            );
        assert_eq!(buffer, expected);
    }
}
