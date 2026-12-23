mod macros;
pub mod prelude;
pub mod presets;
mod rule;
pub mod tests;

use colorgrad::Gradient;
use prelude::*;
use ratatui::{
    prelude::{Alignment, Buffer, Rect},
    style::{Color, Style},
    text::Line,
    widgets::{Padding, Widget, WidgetRef},
};
use std::{cell::RefCell, collections::HashMap};

/// ## _`Rule`_
/// ##### Allows:
///     - Vertical & Horizontal Titles
///         - Allows multiple titles
///         - Titles can be fully colored and styled like normal
///     - Vertical alignment
///     - Horizontal alignment
///     - Dividers just as powerful as titles
///     - Horizontal and vertical padding
///     - Custom inner area
///     - Horizontal and vertical orientation
///     - Gradients through colorgrad
///     - Custom ratatui styling
///     - Start and end symbols
/// ##### Fields:
/// - fg: _`Option<Fg>`_
///     - Foreground color or gradient for the rule
///     - *Default*:
///         - `None`
/// - symbol_set: _`Set`_
///     - The set of characters used to draw the rule
///     - *Default*:
///         - `presets::test_sets::HORIZONTAL`
///         - _"+────────+────────+"_
/// - orientation: _`Orientation`_
///     - Determines whether the rule is horizontal or vertical
///     - *Default*:
///         - `Orientation::Horizontal`
/// - padding: _`Padding`_
///     - Outer padding for the rule area
///     - *Default*:
///         - `Padding::new(0, 0, 0, 0)`
/// - vertical_alignment: _`VerticalAlignment`_
///     - Vertical alignment of the rule
///     - *Default*:
///         - `VerticalAlignment::Center`
/// - horizontal_alignment: _`Alignment`_
///     - Horizontal alignment of the rule
///     - *Default*:
///         - `Alignment::Center`
/// - extra_rep_1: _`usize`_
///     - Extra repetition count for the first segment
///     - *Default*:
///         - `0`
/// - extra_rep_2: _`usize`_
///     - Extra repetition count for the second segment
///     - *Default*:
///         - `0`
/// - bg: _`Option<Bg>`_
///     - Background color or gradient for the rule
///     - *Default*:
///         - `None`
/// - inner: _`Padding`_
///     - Inner margin applied before layout calculation
///     - *Default*:
///         - `Margin::new(1, 1)`
/// - titles: _`Vec<Title>`_
///     - Collection of titles associated with the rule
///     - *Default*:
///         - `Vec::new()`
/// - style: _`Option<Style>`_
///     - Base Ratatui style for the rule
///     - *Default*:
///         - `None`
/// - dividers: _`Option<Vec<Divider>>`_
///     - Collection of dividers associated with the rule
///     - *Default*:
///         - `None`
/// - render: _`bool`_
///     - Determines whether the widget should be rendered at all
///     - Includes Titles, dividers, etc
///     - *Default*:
///         - `true`
/// - render_rule: _`bool`_
///     - Determines whether the rule should be rendered
///     - Doesn't include titles, etc
///     - *Default*:
///         - `true`
/// - render_titles: _`bool`_
///     - Determines whether titles should be rendered
///     - *Default*:
///         - `true`
/// - render_dividers: _`bool`_
///     - Determines whether dividers should be rendered
///     - *Default*:
///         - `true`
/// ```
/// let rule = Rule::new()
///     .horizontal()
///     .fg_solid(Color::White);
/// ```
pub struct Rule {
    pub fg: Option<Fg>,
    pub symbol_set: Set,
    pub orientation: Orientation,
    pub padding: Padding,
    pub vertical_alignment: VerticalAlignment,
    pub horizontal_alignment: Alignment,
    pub extra_rep_1: usize,
    pub extra_rep_2: usize,
    pub bg: Option<Bg>,
    pub inner: Padding,
    pub titles: Vec<Title>,
    pub style: Option<Style>,
    pub dividers: Vec<Divider>,
    pub render: bool,
    pub render_rule: bool,
    pub render_titles: bool,
    pub render_dividers: bool,
}

pub fn create_segment(
    set: &Set,
    base_area: f32,
    extra_rep_1: usize,
    extra_rep_2: usize,
) -> String {
    let var_name = (base_area / 2.0) - 1.0;
    let rep_count = var_name;

    let seg1_len = (rep_count.floor() as usize)
        .saturating_add(extra_rep_1);

    let seg2_len = ((rep_count - 0.5).floor()
        as usize)
        .saturating_add(extra_rep_2);

    let (seg1_left, seg1_right) = match set.left_center
    {
        Some(_) => {
            let left = seg1_len.saturating_sub(1) / 2;
            (
                left,
                seg1_len.saturating_sub(1) - left,
            )
        }
        None => (seg1_len, 0),
    };

    let (seg2_left, seg2_right) = match set
        .right_center
    {
        Some(_) => {
            let left = seg2_len.saturating_sub(1) / 2;
            (
                left,
                seg2_len.saturating_sub(1) - left,
            )
        }
        None => (seg2_len, 0),
    };

    let mut ln =
        String::with_capacity(3 + seg1_len + seg2_len);

    ln.push(set.start);

    ln.extend(std::iter::repeat_n(
        set.rep_1, seg1_left,
    ));

    if let Some(c) = set.left_center {
        ln.push(c);
    }

    ln.extend(std::iter::repeat_n(
        set.rep_1, seg1_right,
    ));

    ln.push(set.center);

    ln.extend(std::iter::repeat_n(
        set.rep_2, seg2_left,
    ));

    if let Some(c) = set.right_center {
        ln.push(c);
    }

    ln.extend(std::iter::repeat_n(
        set.rep_2, seg2_right,
    ));

    ln.push(set.end);

    ln
}

/// # Adds a gradient background to a `Line`
/// ## Parameters:
/// * ln: `Line` = (input text)
/// * bg: `Gradient` = (input gradient)
/// ## Returns:
/// * Line (`ln` with bg gradient)
pub fn add_gradient_bg<
    'i,
    T: Gradient + ?Sized,
    L: Into<Line<'i>>,
>(
    ln: L,
    bg: &T,
) -> Line<'i> {
    let mut ln = ln.into();
    let width = ln.width();
    for (ch, c) in ln
        .spans
        .iter_mut()
        .zip(bg.colors(width))
    {
        ch.style.bg = Some(Color::Rgb(
            (c.r * 255.0) as u8,
            (c.g * 255.0) as u8,
            (c.b * 255.0) as u8,
        ));
    }
    ln
}
/// # Adds a gradient background to a `Line`
/// ## Parameters:
/// * ln: `Into<Line>` = (input text)
/// * bg: `Gradient` = (input gradient)
/// ## Returns:
/// * Line (`ln` with bg gradient)
pub fn add_gradient_fg<
    'i,
    T: Gradient + ?Sized,
    L: Into<Line<'i>>,
>(
    ln: L,
    fg: &T,
) -> Line<'i> {
    let mut ln = ln.into();
    let width = ln.width();
    for (ch, c) in ln
        .spans
        .iter_mut()
        .zip(fg.colors(width))
    {
        ch.style.fg = Some(Color::Rgb(
            (c.r * 255.0) as u8,
            (c.g * 255.0) as u8,
            (c.b * 255.0) as u8,
        ));
    }
    ln
}
pub fn create_raw_spans<'a, T: Into<Line<'a>>>(
    inp: T,
) -> Vec<ratatui::prelude::Span<'a>> {
    let ln = inp.into();
    let str = ln.to_string();
    str.chars()
        .map(|c| {
            ratatui::prelude::Span::raw(c.to_string())
        })
        .collect::<Vec<ratatui::prelude::Span>>()
}

#[cfg(feature = "all")]
impl Widget for Rule {
    fn render(self, area_old: Rect, buf: &mut Buffer) {
        self.render_ref(area_old, buf);
    }
}
impl Widget for &Rule {
    fn render(self, area_old: Rect, buf: &mut Buffer) {
        self.render_ref(area_old, buf);
    }
}
impl WidgetRef for Rule {
    fn render_ref(
        &self,
        area_old: Rect,
        buf: &mut Buffer,
    ) {
        if !self.render {
            return;
        }

        let orientation = self.orientation;
        let h_alignment = self.horizontal_alignment;
        let v_alignment = self.vertical_alignment;

        let p_l_i = self.inner.left;
        let p_r_i = self
            .inner
            .right;
        let p_t_i = self.inner.top;
        let p_b_i = self
            .inner
            .bottom;

        let total_margin_h =
            p_l_i.saturating_add(p_r_i);
        let total_margin_v =
            p_t_i.saturating_add(p_b_i);

        let mut area_new = if area_old.width
            < total_margin_h
            || area_old.height < total_margin_v
        {
            Rect::ZERO
        } else {
            Rect {
                x: area_old
                    .x
                    .saturating_add(p_l_i),
                y: area_old
                    .y
                    .saturating_add(p_t_i),
                width: area_old
                    .width
                    .saturating_sub(total_margin_h),
                height: area_old
                    .height
                    .saturating_sub(total_margin_v),
            }
        };

        let p_l = self
            .padding
            .left;
        let p_r = self
            .padding
            .right;
        let p_t = self
            .padding
            .top;
        let p_b = self
            .padding
            .bottom;

        let (
            content_x,
            content_y,
            content_width,
            content_height,
        ) = match orientation {
            Orientation::Horizontal => {
                let width = area_new
                    .width
                    .saturating_sub(
                        p_l.saturating_add(p_r),
                    );

                let x = area_new
                    .x
                    .saturating_add(p_l);

                let (y, height) = match v_alignment {
                    VerticalAlignment::Top => (
                        area_new
                            .y
                            .saturating_add(p_t),
                        area_new
                            .height
                            .saturating_sub(p_t),
                    ),
                    VerticalAlignment::Bottom => (
                        area_new.y,
                        area_new
                            .height
                            .saturating_sub(p_b),
                    ),
                    VerticalAlignment::Center => (
                        area_new
                            .y
                            .saturating_add(p_t),
                        area_new
                            .height
                            .saturating_sub(
                                p_t.saturating_add(
                                    p_b,
                                ),
                            ),
                    ),
                };

                (x, y, width, height)
            }

            Orientation::Vertical => {
                let height = area_new
                    .height
                    .saturating_sub(
                        p_t.saturating_add(p_b),
                    );

                let y = area_new
                    .y
                    .saturating_add(p_t);

                let (x, width) = match h_alignment {
                    Alignment::Left => (
                        area_new
                            .x
                            .saturating_add(p_l),
                        area_new
                            .width
                            .saturating_sub(p_l),
                    ),
                    Alignment::Right => (
                        area_new.x,
                        area_new
                            .width
                            .saturating_sub(p_r),
                    ),
                    Alignment::Center => (
                        area_new
                            .x
                            .saturating_add(p_l),
                        area_new
                            .width
                            .saturating_sub(
                                p_l.saturating_add(
                                    p_r,
                                ),
                            ),
                    ),
                };

                (x, y, width, height)
            }
        };

        if content_width == 0 || content_height == 0 {
            return;
        }

        let seg_len = match orientation {
            Orientation::Horizontal => {
                content_width as f32
            }
            Orientation::Vertical => {
                content_height as f32
            }
        };

        let mut ln: Line =
            create_raw_spans(create_segment(
                &self.symbol_set,
                seg_len,
                self.extra_rep_1,
                self.extra_rep_2,
            ))
            .into();

        if let Some(style) = self.style {
            ln.style = style;
        }

        let ln_width =
            (ln.width() as u16).min(content_width);

        let content_right =
            content_x.saturating_add(content_width);
        let content_bottom =
            content_y.saturating_add(content_height);

        match orientation {
            Orientation::Horizontal => {
                area_new.x = match h_alignment {
                    Alignment::Left => content_x,
                    Alignment::Center => content_x
                        .saturating_add(
                            content_width
                                .saturating_sub(
                                    ln_width,
                                )
                                / 2,
                        ),
                    Alignment::Right => content_right
                        .saturating_sub(ln_width),
                };

                area_new.y = match v_alignment {
                    VerticalAlignment::Top => {
                        content_y
                    }
                    VerticalAlignment::Center => {
                        content_y.saturating_add(
                            content_height
                                .saturating_sub(1)
                                .div_ceil(2),
                        )
                    }
                    VerticalAlignment::Bottom => {
                        content_bottom
                            .saturating_sub(1)
                    }
                };

                area_new.width = ln_width;
                area_new.height = 1;
            }

            Orientation::Vertical => {
                area_new.x = match h_alignment {
                    Alignment::Left => content_x,
                    Alignment::Center => content_x
                        .saturating_add(
                            content_width
                                .saturating_sub(1)
                                / 2,
                        ),
                    Alignment::Right => {
                        content_right.saturating_sub(1)
                    }
                }
                .saturating_sub(
                    self.extra_rep_1 as u16,
                );

                let seg_h =
                    ln_width.min(content_height);

                area_new.y = match v_alignment {
                    VerticalAlignment::Top => {
                        content_y
                    }
                    VerticalAlignment::Center => {
                        content_y.saturating_add(
                            content_height
                                .saturating_sub(seg_h)
                                / 2,
                        )
                    }
                    VerticalAlignment::Bottom => {
                        content_bottom
                            .saturating_sub(seg_h)
                    }
                };

                area_new.width = 1;
                area_new.height = seg_h;
            }
        }

        if self.render_rule {
            if let Some(Bg::Solid(color)) = self
                .bg
                .as_ref()
            {
                ln.style.bg = Some(*color);
            } else if let Some(Bg::Gradient(bg)) = self
                .bg
                .as_ref()
            {
                ln = add_gradient_bg(ln, bg.as_ref());
            }

            if let Some(Fg::Solid(color)) = self
                .fg
                .as_ref()
            {
                ln.style.fg = Some(*color);
            } else if let Some(Fg::Gradient(fg)) = self
                .fg
                .as_ref()
            {
                ln = add_gradient_fg(ln, fg.as_ref());
            }

            self.__render_rule__(area_new, buf, &ln);
        }

        let title_positions =
            RefCell::new(HashMap::new());

        if self.render_titles {
            self.__render_titles__(
                area_new,
                buf,
                title_positions.borrow_mut(),
            );
        }

        if self.render_dividers {
            self.__render_dividers__(
                buf,
                title_positions.borrow(),
            );
        }
    }
}
