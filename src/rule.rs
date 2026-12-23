use crate::{Rule, prelude::*};
use colorgrad::Gradient;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, HorizontalAlignment, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Padding,
};
use std::{
    cell::{Ref, RefMut},
    collections::HashMap,
};

#[cfg(feature = "all")]
impl Default for Rule {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "all")]
impl Rule {
    /// Creates a new `Rule` instance with default settings
    /// ```rust
    /// let rule = Rule::new();
    /// ```
    /// ##### Fields:
    /// - fg: _`Option<Fg>`_
    ///     - The foreground color or gradient of the rule
    ///     - *Default*: `None`
    /// - symbol_set: _`Set`_
    ///     - The character set used to draw the rule's symbols
    ///     - *Default*: `Set { start: '─', end: '─', center: '─', rep_1: '─', rep_2: '─', left_center: None, right_center: None }`
    /// - padding: _`Padding`_
    ///     - The outer padding applied around the rule
    ///     - *Default*: `Padding::new(0, 0, 0, 0)`
    /// - orientation: _`Orientation`_
    ///     - Determines if the rule is rendered horizontally or vertically
    ///     - *Default*: `Orientation::Horizontal`
    /// - horizontal_alignment: _`Alignment`_
    ///     - The horizontal alignment layout for the rule
    ///     - *Default*: `Alignment::Center`
    /// - vertical_alignment: _`VerticalAlignment`_
    ///     - The vertical alignment layout for the rule
    ///     - *Default*: `VerticalAlignment::Center`
    /// - bg: _`Option<Bg>`_
    ///     - The background color or gradient of the rule
    ///     - *Default*: `None`
    /// - inner: _`Padding`_
    ///     - The inner margin applied prior to layout calculations
    ///     - *Default*: `Padding::new(1, 1, 1, 1)`
    /// - extra_rep_1: _`usize`_
    ///     - Extra repetition count for the first segment
    ///     - *Default*: `0`
    /// - extra_rep_2: _`usize`_
    ///     - Extra repetition count for the second segment
    ///     - *Default*: `0`
    /// - titles: _`Vec<Title>`_
    ///     - A collection of titles associated with the rule
    ///     - *Default*: `Vec::new()`
    /// - style: _`Option<Style>`_
    ///     - The base Ratatui style applied to the rule
    ///     - *Default*: `None`
    /// - render: _`bool`_
    ///     - Controls whether the base rule should be rendered
    ///     - *Default*: `true`
    /// - render_rule: _`bool`_
    ///     - Controls overall widget rendering state
    ///     - *Default*: `true`
    /// - render_dividers: _`bool`_
    ///     - Controls whether dividers associated with the rule are rendered
    ///     - *Default*: `true`
    /// - render_titles: _`bool`_
    ///     - Controls whether titles associated with the rule are rendered
    ///     - *Default*: `true`
    pub fn new() -> Self {
        Self {
            fg: None,
            symbol_set: Set {
                start: '─',
                end: '─',
                center: '─',
                rep_1: '─',
                rep_2: '─',
                left_center: None,
                right_center: None,
            },
            padding: Padding::new(0, 0, 0, 0),
            orientation: Orientation::Horizontal,
            horizontal_alignment: Alignment::Center,
            vertical_alignment:
                VerticalAlignment::Center,
            bg: None,
            inner: Padding::new(1, 1, 1, 1),
            extra_rep_1: 0,
            extra_rep_2: 0,
            titles: Vec::new(),
            style: None,
            dividers: Vec::new(),
            render: true,
            render_rule: true,
            render_dividers: true,
            render_titles: true,
        }
    }
    /// Renders the rule
    /// **Not meant to be called manually**
    pub fn __render_rule__(
        &self,
        area_new: Rect,
        buf: &mut Buffer,
        ln: &Line,
    ) {
        match self.orientation {
            Orientation::Horizontal => {
                buf.set_line(
                    area_new.left(),
                    area_new.y,
                    ln,
                    area_new.width,
                );
            }
            Orientation::Vertical => {
                for (offset, span) in ln
                    .iter()
                    .take(area_new.height as usize)
                    .enumerate()
                {
                    buf.set_span(
                        area_new.x,
                        area_new.y + offset as u16,
                        span,
                        1,
                    );
                }
            }
        }
    }

    /// Renders titles
    /// **Not meant to be called manually**
    pub fn __render_titles__(
        &self,
        area_new: Rect,
        buf: &mut Buffer,
        mut title_positions: RefMut<
            HashMap<u16, (u16, u16, u16)>,
        >,
    ) {
        let mut ord: u16 = 0;

        match self.orientation {
            Orientation::Horizontal => {
                let area_right = area_new.right();

                for title in &self.titles {
                    if !title.render {
                        continue;
                    }

                    let title_w = title
                        .title
                        .width()
                        as u16;

                    if area_new.width
                        < title_w.saturating_add(2)
                    {
                        continue;
                    }

                    let inner_left = area_new
                        .x
                        .saturating_add(
                            title
                                .margin
                                .left,
                        );

                    let inner_right = area_right
                        .saturating_sub(
                            title
                                .margin
                                .right,
                        );

                    let inner_w = inner_right
                        .saturating_sub(inner_left);

                    let x = match title.title.alignment {
                        Some(HorizontalAlignment::Center) => {
                            inner_left.saturating_add(
                                inner_w.saturating_sub(title_w) / 2,
                            )
                        }
                        Some(HorizontalAlignment::Right) => {
                            inner_right.saturating_sub(title_w)
                        }
                        Some(HorizontalAlignment::Left) | None => inner_left,
                    };

                    buf.set_line(
                        x,
                        area_new.y,
                        &title.title,
                        title_w,
                    );

                    ord += 1;

                    title_positions.insert(
                        ord,
                        (
                            x, area_new.y, title_w,
                        ),
                    );
                }
            }

            Orientation::Vertical => {
                let area_bottom = area_new.bottom();
                let area_x = area_new.x;
                let area_y = area_new.y;

                for title in &self.titles {
                    if !title.render {
                        continue;
                    }

                    let line_style = title
                        .title
                        .style;

                    let col_h = title
                        .title
                        .spans
                        .iter()
                        .map(|span| {
                            span.content
                                .chars()
                                .count()
                        })
                        .sum::<usize>()
                        as u16;

                    if col_h == 0
                        || area_new.height
                            < col_h.saturating_add(2)
                    {
                        continue;
                    }

                    let inner_top = area_y
                        .saturating_add(
                            title
                                .margin
                                .top,
                        );

                    let inner_bottom = area_bottom
                        .saturating_sub(
                            title
                                .margin
                                .bottom,
                        );

                    let inner_h = inner_bottom
                        .saturating_sub(inner_top);

                    let y = match title.title.alignment {
                        Some(HorizontalAlignment::Center) => {
                            inner_top.saturating_add(
                                inner_h.saturating_sub(col_h) / 2,
                            )
                        }
                        Some(HorizontalAlignment::Right) => {
                            inner_bottom.saturating_sub(col_h)
                        }
                        Some(HorizontalAlignment::Left) | None => {
                            inner_top
                        }
                    };

                    let mut offset = 0u16;

                    for span in &title
                        .title
                        .spans
                    {
                        let effective = line_style
                            .patch(span.style);

                        for ch in span
                            .content
                            .chars()
                        {
                            let mut encoded = [0u8; 4];
                            let glyph = ch
                                .encode_utf8(
                                    &mut encoded,
                                );

                            let styled = Span::styled(
                                &*glyph, effective,
                            );

                            let row_y = y
                                .saturating_add(
                                    offset,
                                );
                            let w = (styled.width()
                                as u16)
                                .max(1);

                            buf.set_span(
                                area_x, row_y,
                                &styled, w,
                            );

                            buf.set_style(
                                Rect::new(
                                    area_x, row_y, w,
                                    1,
                                ),
                                effective,
                            );

                            offset += 1;
                        }
                    }

                    ord += 1;

                    title_positions.insert(
                        ord,
                        (area_x, y, col_h),
                    );
                }
            }
        }
    }

    /// Renders dividers between their indexed titles
    /// **Not meant to be called manually**
    pub fn __render_dividers__(
        &self,
        buf: &mut Buffer,
        title_positions: Ref<
            HashMap<u16, (u16, u16, u16)>,
        >,
    ) {
        if self
            .dividers
            .is_empty()
        {
            return;
        }

        let positions = title_positions;
        let horizontal = matches!(
            self.orientation,
            Orientation::Horizontal
        );

        for divider in &self.dividers {
            if !divider.render {
                continue;
            }

            let [idx1, idx2] = divider.title_indexes;

            let Some(&(x1, y1, w1)) =
                positions.get(&(idx1 as u16))
            else {
                continue;
            };

            let Some(&(x2, y2, w2)) =
                positions.get(&(idx2 as u16))
            else {
                continue;
            };

            let (start, end) = if horizontal {
                if x1 <= x2 {
                    (
                        x1.saturating_add(w1),
                        x2,
                    )
                } else {
                    (
                        x2.saturating_add(w2),
                        x1,
                    )
                }
            } else if y1 <= y2 {
                (
                    y1.saturating_add(w1),
                    y2,
                )
            } else {
                (
                    y2.saturating_add(w2),
                    y1,
                )
            };

            let text_width = divider
                .text
                .width()
                as u16;
            let gap = end.saturating_sub(start);

            let half_width = text_width / 2;

            let (render_x, render_y) = if horizontal {
                (
                    start
                        .saturating_add(gap / 2)
                        .saturating_sub(half_width)
                        .saturating_add(
                            divider
                                .margin
                                .left,
                        )
                        .saturating_sub(
                            divider
                                .margin
                                .right,
                        ),
                    y1,
                )
            } else {
                (
                    x1,
                    start
                        .saturating_add(gap / 2)
                        .saturating_sub(half_width)
                        .saturating_add(
                            divider
                                .margin
                                .top,
                        )
                        .saturating_sub(
                            divider
                                .margin
                                .bottom,
                        ),
                )
            };

            if horizontal {
                buf.set_line(
                    render_x,
                    render_y,
                    &divider.text,
                    text_width,
                );
            } else {
                for (n, span) in divider
                    .text
                    .iter()
                    .enumerate()
                {
                    buf.set_span(
                        render_x,
                        render_y
                            .saturating_add(n as u16),
                        span,
                        1,
                    );
                }
            }
        }
    }

    /// Sets the inner margin for the rule
    /// **Accepts:**
    /// `Padding`
    /// ```rust
    /// Rule::new().inner(Padding::new(1, 1, 1, 1));
    /// ```
    pub fn inner(mut self, margin: Padding) -> Self {
        self.inner = margin;
        self
    }

    /// Sets the extra repetition count for the first segment
    /// **Accepts:**
    /// `usize`
    /// ```rust
    /// Rule::new().extra_rep_1(1);
    /// ```
    pub fn extra_rep_1(mut self, rep: usize) -> Self {
        self.extra_rep_1 = rep;
        self
    }

    /// Sets the extra repetition count for the second segment
    /// **Accepts:**
    /// `usize`
    /// ```rust
    /// Rule::new().extra_rep_2(1);
    /// ```
    pub fn extra_rep_2(mut self, rep: usize) -> Self {
        self.extra_rep_2 = rep;
        self
    }

    /// Sets the extra repetition counts for both segments
    /// **Accepts:**
    /// `usize`, `usize`
    /// ```rust
    /// Rule::new().extra_rep(1, 1);
    /// ```
    pub fn extra_rep(
        mut self,
        rep_1: usize,
        rep_2: usize,
    ) -> Self {
        self.extra_rep_1 = rep_1;
        self.extra_rep_2 = rep_2;
        self
    }

    /// Sets a gradient for the background
    /// **Accepts:**
    /// Any `colorgrad` gradient
    /// ```rust
    /// Rule::new().bg_gradient(colorgrad::preset::warm());
    /// ```
    pub fn bg_gradient<G: Gradient + 'static>(
        mut self,
        g: G,
    ) -> Self {
        self.bg = Some(Bg::Gradient(
            Box::<G>::new(g),
        ));
        self
    }

    /// Sets a solid background color
    /// **Accepts:**
    /// `Color`
    /// ```rust
    /// Rule::new().bg_solid(Color::White);
    /// ```
    pub fn bg_solid(mut self, bg: Color) -> Self {
        self.bg = Some(Bg::Solid(bg));
        self
    }

    /// Creates a new vertical rule instance
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Rule::new_vertical();
    /// ```
    pub fn new_vertical() -> Self {
        Self::new().vertical()
    }

    /// Creates a new rule from a given symbol set
    /// **Accepts:**
    /// `Set`
    /// ```rust
    /// Rule::from_set(Set::default());
    /// ```
    pub fn from_set(set: Set) -> Self {
        Self::new().set(set)
    }

    /// Creates a new rule with a foreground gradient
    /// **Accepts:**
    /// Any `colorgrad` gradient
    /// ```rust
    /// Rule::new_fg_gradient(colorgrad::preset::warm());
    /// ```
    pub fn new_fg_gradient<G: Gradient + 'static>(
        gradient: G,
    ) -> Self {
        Self::new().fg_gradient(gradient)
    }

    /// Creates a new rule with a background gradient
    /// **Accepts:**
    /// Any `colorgrad` gradient
    /// ```rust
    /// Rule::new_bg_gradient(colorgrad::preset::warm());
    /// ```
    pub fn new_bg_gradient<G: Gradient + 'static>(
        gradient: G,
    ) -> Self {
        Self::new().bg_gradient(gradient)
    }

    /// Sets a gradient for the foreground
    /// **Accepts:**
    /// Any `colorgrad` gradient
    /// ```rust
    /// Rule::new().fg_gradient(colorgrad::preset::warm());
    /// ```
    pub fn fg_gradient<G: Gradient + 'static>(
        mut self,
        gradient: G,
    ) -> Self {
        self.fg = Some(Fg::Gradient(
            Box::<G>::new(gradient),
        ));
        self
    }

    /// Sets a solid foreground color
    /// **Accepts:**
    /// `Color`
    /// ```rust
    /// Rule::new().fg_solid(Color::White);
    /// ```
    pub fn fg_solid(mut self, c: Color) -> Self {
        self.fg = Some(Fg::Solid(c));
        self
    }

    /// Sets the foreground variant
    /// **Accepts:**
    /// `Fg`
    /// ```rust
    /// Rule::new().fg(Fg::Solid(Color::White));
    /// ```
    pub fn fg(mut self, fg: Fg) -> Self {
        self.fg = Some(fg);
        self
    }

    /// Sets both left and right padding
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Rule::new().horizontal_padding(1);
    /// ```
    pub fn horizontal_padding(
        mut self,
        padding: u16,
    ) -> Self {
        self.padding
            .right = padding;
        self.padding
            .left = padding;
        self
    }

    /// Sets both top and bottom padding
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Rule::new().vertical_padding(1);
    /// ```
    pub fn vertical_padding(
        mut self,
        padding: u16,
    ) -> Self {
        self.padding
            .bottom = padding;
        self.padding
            .top = padding;
        self
    }

    /// Sets the right padding
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Rule::new().right_padding(1);
    /// ```
    pub fn padding_right(
        mut self,
        padding: u16,
    ) -> Self {
        self.padding
            .right = padding;
        self
    }

    /// Sets the left padding
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Rule::new().left_padding(1);
    /// ```
    pub fn padding_left(
        mut self,
        padding: u16,
    ) -> Self {
        self.padding
            .left = padding;
        self
    }

    /// Sets the top padding
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Rule::new().top_padding(1);
    /// ```
    pub fn top_padding(
        mut self,
        padding: u16,
    ) -> Self {
        self.padding
            .top = padding;
        self
    }

    /// Sets the bottom padding
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Rule::new().bottom_padding(1);
    /// ```
    pub fn bottom_padding(
        mut self,
        padding: u16,
    ) -> Self {
        self.padding
            .bottom = padding;
        self
    }

    /// Sets the style for the rule
    /// **Accepts:**
    /// `Style`
    /// ```rust
    /// Rule::new().style(Style::new());
    /// ```
    pub fn style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }

    /// Resets the style for the rule
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Rule::new().reset_style();
    /// ```
    pub fn reset_style(mut self) -> Self {
        self.style = Some(Style::new());
        self
    }

    /// Configures the rule using a symbol set
    /// **Accepts:**
    /// `Set`
    /// ```rust
    /// Rule::new().set(Set::default());
    /// ```
    pub fn set(mut self, set: Set) -> Self {
        self = self
            .end(set.end)
            .start(set.start)
            .rep_2(set.rep_2)
            .rep_1(set.rep_1)
            .center(set.center);

        if let Some(lc) = set.left_center {
            self = self.left_center(lc);
        }
        if let Some(rc) = set.right_center {
            self = self.right_center(rc);
        }

        self
    }
    /// Sets the rule orientation to horizontal
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Rule::new().horizontal();
    /// ```
    pub fn horizontal(mut self) -> Self {
        self.orientation = Orientation::Horizontal;
        self
    }

    /// Sets the collection of titles for the rule
    /// **Accepts:**
    /// `Vec<Title>`
    /// ```rust
    /// Rule::new().titles(vec![Title::new("Title")]);
    /// ```
    pub fn titles(
        mut self,
        titles: Vec<Title>,
    ) -> Self {
        self.titles = titles;
        self
    }

    /// Sets the rule orientation to vertical
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Rule::new().vertical();
    /// ```
    pub fn vertical(mut self) -> Self {
        self.orientation = Orientation::Vertical;
        self
    }

    /// Sets the secondary repetition symbol (`rep_2`)
    /// **Accepts:**
    /// `char`
    /// ```rust
    /// Rule::new().rep_2('─');
    /// ```
    pub fn rep_2(mut self, symb: char) -> Self {
        self.symbol_set
            .rep_2 = symb;
        self
    }

    /// Sets the primary repetition symbol (`rep_1`)
    /// **Accepts:**
    /// `char`
    /// ```rust
    /// Rule::new().rep_1('─');
    /// ```
    pub fn rep_1(mut self, symb: char) -> Self {
        self.symbol_set
            .rep_1 = symb;
        self
    }

    /// Sets the start symbol of the rule
    /// **Accepts:**
    /// `char`
    /// ```rust
    /// Rule::new().start('+');
    /// ```
    pub fn start(mut self, symb: char) -> Self {
        self.symbol_set
            .start = symb;
        self
    }

    /// Sets the end symbol of the rule
    /// **Accepts:**
    /// `char`
    /// ```rust
    /// Rule::new().end('+');
    /// ```
    pub fn end(mut self, symb: char) -> Self {
        self.symbol_set
            .end = symb;
        self
    }

    /// Sets the center symbol of the rule
    /// **Accepts:**
    /// `char`
    /// ```rust
    /// Rule::new().center('+');
    /// ```
    pub fn center(mut self, symb: char) -> Self {
        self.symbol_set
            .center = symb;
        self
    }

    /// Sets both primary and secondary repetition symbols (`rep_1`, `rep_2`) at once.
    /// **Accepts:**
    /// `char`
    /// ```rust
    /// Rule::new().main_symbol('─');
    /// ```
    pub fn main_symbol(mut self, symb: char) -> Self {
        self = self
            .rep_1(symb)
            .rep_2(symb);
        self
    }

    /// Sets the padding for the rule
    /// **Accepts:**
    /// `Padding`
    /// ```rust
    /// Rule::new().padding(Padding::new(1, 1, 1, 1));
    /// ```
    pub fn padding(
        mut self,
        padding: Padding,
    ) -> Self {
        self.padding = padding;
        self
    }

    /// Sets the orientation of the rule.
    /// **Accepts:**
    /// `Orientation`
    /// ```rust
    /// Rule::new().orientation(Orientation::Horizontal);
    /// ```
    pub fn orientation(
        mut self,
        orientation: Orientation,
    ) -> Self {
        self.orientation = orientation;
        self
    }

    /// Adds a title to the rule's collection of titles
    /// **Accepts:**
    /// `Title`
    /// ```rust
    /// Rule::new().title(
    ///     Title::new("Main Title")
    /// );
    /// ```
    pub fn title(mut self, title: Title) -> Self {
        self.titles
            .push(title);
        self
    }

    /// Sets the style for the last added title
    /// **Accepts:**
    /// `Style`
    /// ```rust
    /// Rule::new()
    ///     .title(
    ///         Title::new("Title")
    ///     )
    ///     .title_style(
    ///         Style::new().bold()
    ///     );
    /// ```
    pub fn title_style(
        mut self,
        style: Style,
    ) -> Self {
        if let Some(t) = self
            .titles
            .last_mut()
        {
            t.title = t
                .title
                .clone()
                .style(style);
        }
        self
    }

    /// Sets the horizontal alignment of the last title
    /// **Accepts:**
    /// `Alignment`
    /// ```rust
    /// Rule::new()
    ///     .title(
    ///         Title::new("Title")
    ///     )
    ///     .hor_title_alignment(
    ///         Alignment::Top
    ///     );
    /// ```
    pub fn hor_title_alignment(
        mut self,
        al: Alignment,
    ) -> Self {
        if let Some(title) = self
            .titles
            .last_mut()
        {
            title
                .title
                .alignment = Some(match al {
                Alignment::Center => {
                    HorizontalAlignment::Center
                }
                Alignment::Right => {
                    HorizontalAlignment::Right
                }
                Alignment::Left => {
                    HorizontalAlignment::Left
                }
            });
        }
        self
    }

    /// Sets the vertical alignment of the last title
    /// **Accepts:**
    /// `VerticalAlignment`
    /// ```rust
    /// Rule::new()
    ///     .vertical()
    ///     .title(
    ///         Title::new("Title")
    ///     )
    ///     .vert_title_alignment(
    ///         VerticalAlignment::Top
    ///     );
    /// ```
    pub fn vert_title_alignment(
        mut self,
        al: VerticalAlignment,
    ) -> Self {
        if let Some(title) = self
            .titles
            .last_mut()
        {
            title
                .title
                .alignment = Some(match al {
                VerticalAlignment::Center => {
                    HorizontalAlignment::Center
                }
                VerticalAlignment::Bottom => {
                    HorizontalAlignment::Right
                }
                VerticalAlignment::Top => {
                    HorizontalAlignment::Left
                }
            });
        }
        self
    }

    /// Sets the center symbol for the left side of the widget
    /// Useful for aesthetics
    /// ```rust
    /// Rule::new().left_center('#');
    /// ```
    /// +--#--+-----+
    pub fn left_center(mut self, symb: char) -> Self {
        self.symbol_set
            .left_center = Some(symb);
        self
    }

    /// Sets the center symbol for the right side of the widget
    /// Useful for aesthetics
    /// ```rust
    /// Rule::new().right_center('$');
    /// ```
    /// +-----+--$--+
    pub fn right_center(mut self, symb: char) -> Self {
        self.symbol_set
            .right_center = Some(symb);
        self
    }

    /// Stops the rule from being rendered
    /// **Titles need to be disabled seperately**
    /// ```rust
    /// Rule::new().disabled();
    /// ```
    pub fn disabled(mut self) -> Self {
        self.render = false;
        self
    }

    /// Enables rendering of the rule
    /// _Enabled by default_
    /// ```rust
    /// Rule::new().enabled();
    /// ```
    pub fn enabled(mut self) -> Self {
        self.render = false;
        self
    }

    /// Should the widget be rendered?
    /// Includes all titles and dividers
    /// ```rust
    /// Rule::new().render_(false);
    /// ```
    pub fn render_(mut self, render: bool) -> Self {
        self.render = render;
        self
    }

    /// Sets rendering of all titles to false
    /// ```rust
    /// Rule::new().disable_titles();
    /// ```
    pub fn disable_titles(mut self) -> Self {
        for title in &mut self.titles {
            title.render = false;
        }
        self
    }

    /// Don't render titles even if the title's `render` field is set to true
    /// ```rust
    /// Rule::new().dont_render_titles();
    /// ```
    pub fn dont_render_titles(mut self) -> Self {
        self.render_titles = false;
        self
    }

    /// Render titles
    /// ```rust
    /// Rule::new().render_titles();
    /// ```
    pub fn render_titles(mut self) -> Self {
        self.render_titles = true;
        self
    }

    /// Don't render dividers even if the divider's `render` field is set to true
    /// ```rust
    /// Rule::new().dont_render_dividers();
    /// ```
    pub fn dont_render_dividers(mut self) -> Self {
        self.render_dividers = false;
        self
    }

    /// Render dividers
    /// ```rust
    /// Rule::new().render_dividers();
    /// ```
    pub fn render_dividers(mut self) -> Self {
        self.render_dividers = true;
        self
    }

    /// Sets rendering of all titles to true
    /// If the rule's `render_titles` field is set to true, they won't be rendered regardless
    /// ```rust
    /// Rule::new().enable_titles();
    /// ```
    pub fn enable_titles(mut self) -> Self {
        for title in &mut self.titles {
            title.render = true;
        }
        self
    }
    /// Adds a divider
    /// **Accepts:**
    /// `Divider`
    /// ```rust
    /// Rule::new().divider(Divider::new().text("<$>"));
    /// ```
    pub fn divider(
        mut self,
        divider: Divider,
    ) -> Self {
        self.dividers
            .push(divider);
        self
    }
    /// Sets the horizontal alignment of the rule to the right
    /// **Accepts:**
    /// `()`
    /// ```
    /// Rule::new().right();
    /// ```
    pub fn right(mut self) -> Self {
        self.horizontal_alignment = Alignment::Right;
        self
    }

    /// Sets the horizontal alignment of the rule to the left
    /// **Accepts:**
    /// `()`
    /// ```
    /// Rule::new().left();
    /// ```
    pub fn left(mut self) -> Self {
        self.horizontal_alignment = Alignment::Left;
        self
    }

    /// Centers the rule horizontally
    /// **Accepts:**
    /// `()`
    /// ```
    /// Rule::new().centered_hor();
    /// ```
    pub fn centered_hor(mut self) -> Self {
        self.horizontal_alignment = Alignment::Center;
        self
    }

    /// Centers the rule vertically
    /// **Accepts:**
    /// `()`
    /// ```
    /// Rule::new().centered_vert();
    /// ```
    pub fn centered_vert(mut self) -> Self {
        self.vertical_alignment =
            VerticalAlignment::Center;
        self
    }

    /// Sets the vertical alignment of the rule to the top
    /// **Accepts:**
    /// `()`
    /// ```
    /// Rule::new().top();
    /// ```
    pub fn top(mut self) -> Self {
        self.vertical_alignment =
            VerticalAlignment::Top;
        self
    }

    /// Sets the vertical alignment of the rule to the bottom
    /// **Accepts:**
    /// `()`
    /// ```
    /// Rule::new().bottom();
    /// ```
    pub fn bottom(mut self) -> Self {
        self.vertical_alignment =
            VerticalAlignment::Bottom;
        self
    }
}
