use crate::{
    add_gradient_bg, add_gradient_fg, create_raw_spans,
};
use colorgrad::Gradient;
use derive_builder::Builder;
use getset::{Getters, Setters};
use ratatui::{
    layout::HorizontalAlignment,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Padding,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
/// ### _`Title`_
/// Used to create a title with text, margin, and rendering options for a rule
/// ##### Fields:
/// - title: _`Line<'_>`_
///     - The text content and styling of the title
/// - margin: _`Padding`_
///     - The margin applied around the title
///     - *Default*:
///         - `Padding(1, 1, 1, 1)`
/// - render: _`bool`_
///     - Determines whether the title should be rendered
///     - *Default*:
///         - `true`
/// ```rust
/// let title = Title::new("My Title")
///     .margin(Padding::new(1, 1, 1, 1))
///     .fg_solid(Color::White);
/// ```
pub struct Title {
    pub title: Line<'static>,
    pub margin: Padding,
    pub render: bool,
    pub x: u16,
    pub y: u16,
}
impl Title {
    /// Disables rendering of the title
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").disabled();
    /// ```
    pub fn disabled(mut self) -> Self {
        self.render = false;
        self
    }

    /// Enables rendering of the title
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").enabled();
    /// ```
    pub fn enabled(mut self) -> Self {
        self.render = true;
        self
    }

    /// Sets the title text line
    /// **Accepts:**
    /// `Into<Line<'static>>`
    /// ```rust
    /// Title::new("Test").title(Line::from("New Title"));
    /// ```
    pub fn title(
        mut self,
        title: Line<'static>,
    ) -> Self {
        self.title = title;
        self
    }

    /// Resets the title text to default
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").reset_title();
    /// ```
    pub fn reset_title(mut self) -> Self {
        self.title = Line::default();
        self
    }

    /// Sets the margin for the title
    /// **Accepts:**
    /// `Padding`
    /// ```rust
    /// Title::new("Test").margin(Padding::new(1, 1, 1, 1));
    /// ```
    pub fn margin(mut self, margin: Padding) -> Self {
        self.margin = margin;
        self
    }

    /// Resets the margin to default values
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").reset_margin();
    /// ```
    pub fn reset_margin(mut self) -> Self {
        self.margin = Padding::new(1, 1, 1, 1);
        self
    }

    /// Creates a new `Title` instance
    /// **Accepts:**
    /// `Into<String>`
    /// ```rust
    /// Title::new("Main Title");
    /// ```
    pub fn new<I: Into<String>>(text: I) -> Self {
        let mut title = Self {
            title: create_raw_spans(text.into())
                .into(),
            margin: Padding::new(1, 1, 1, 1),
            render: true,
            x: 0,
            y: 0,
        };
        title
            .title
            .alignment =
            Some(HorizontalAlignment::Center);
        title
    }

    /// Sets a solid foreground color for the title
    /// **Accepts:**
    /// `Color`
    /// ```rust
    /// Title::new("Test").fg_solid(Color::White);
    /// ```
    pub fn fg_solid(mut self, c: Color) -> Self {
        for span in &mut self
            .title
            .spans
        {
            span.style.fg = Some(c);
        }
        self
    }

    /// Sets a gradient for the title foreground
    /// **Accepts:**
    /// Any `colorgrad` gradient
    /// ```rust
    /// Title::new("Test").fg_gradient(colorgrad::preset::warm());
    /// ```
    pub fn fg_gradient<T: Gradient>(
        mut self,
        g: T,
    ) -> Self {
        self.title = add_gradient_fg(self.title, &g);
        self
    }

    /// Sets a solid background color for the title
    /// **Accepts:**
    /// `Color`
    /// ```rust
    /// Title::new("Test").bg_solid(Color::Black);
    /// ```[
    pub fn bg_solid(mut self, c: Color) -> Self {
        self.title
            .style
            .bg = Some(c);
        self
    }

    /// Sets a gradient for the title background
    /// **Accepts:**
    /// Any `colorgrad` gradient
    /// ```rust
    /// Title::new("Test").bg_gradient(colorgrad::preset::warm());
    /// ```
    pub fn bg_gradient<T: Gradient>(
        mut self,
        g: T,
    ) -> Self {
        self.title = add_gradient_bg(self.title, &g);
        self
    }

    /// Sets the style for the title
    /// **Accepts:**
    /// `Style`
    /// ```rust
    /// Title::new("Test").style(Style::new());
    /// ```
    pub fn style(mut self, style: Style) -> Self {
        self.title = self
            .title
            .style(style);
        self
    }

    /// Resets the foreground color of the title
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").reset_fg();
    /// ```
    pub fn reset_fg(mut self) -> Self {
        self.title
            .style
            .fg = None;
        self
    }

    /// Resets the background color of the title
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").reset_bg();
    /// ```
    pub fn reset_bg(mut self) -> Self {
        self.title
            .style
            .bg = None;
        self
    }

    /// Sets the alignment to the right
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").right();
    /// ```
    pub fn right(mut self) -> Self {
        self.title
            .alignment =
            Some(HorizontalAlignment::Right);
        self
    }

    /// Sets the alignment to the left
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").left();
    /// ```
    pub fn left(mut self) -> Self {
        self.title
            .alignment =
            Some(HorizontalAlignment::Left);
        self
    }

    /// Sets the alignment to the top
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").top();
    /// ```
    pub fn top(mut self) -> Self {
        self.title
            .alignment =
            Some(HorizontalAlignment::Left);
        self
    }

    /// Sets the alignment to the bottom
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").bottom();
    /// ```
    pub fn bottom(mut self) -> Self {
        self.title
            .alignment =
            Some(HorizontalAlignment::Right);
        self
    }

    /// Centers the title according to the rule orientation
    /// **Accepts:**
    /// `()`
    /// ```rust
    /// Title::new("Test").centered();
    /// ```
    /// **+----Test----+**
    pub fn centered(mut self) -> Self {
        self.title
            .alignment =
            Some(HorizontalAlignment::Center);
        self
    }
}

pub enum Bg {
    Solid(Color),
    Gradient(Box<dyn Gradient>),
}

pub enum Fg {
    Solid(Color),
    Gradient(Box<dyn Gradient>),
}

/// ### Symbol set struct
/// ```
/// let set = Set {
///     start: '+',
///     rep_1: '─',
///     center: '+',
///     rep_2: '─',
///     end: '+',
/// };
/// let rule = Rule::from_set(set);
/// // Contents would be "+───+───+"
/// frame.render_widget(rule, frame.area());
/// ```
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize)
)]
#[derive(Builder, Getters, Setters, Debug, Clone)]
pub struct Set {
    #[builder(default = "'─'")]
    pub start: char,
    #[builder(default = "'─'")]
    pub end: char,
    #[builder(default = "'─'")]
    pub rep_1: char,
    #[builder(default = "'─'")]
    pub rep_2: char,
    #[builder(default = "'─'")]
    pub center: char,
    #[builder(default = "None")]
    pub left_center: Option<char>,
    #[builder(default = "None")]
    pub right_center: Option<char>,
}
/// ### _`Divider`_
/// Used to create a divider with text, padding, and styling
/// ##### Fields:
/// - text: _`Line`_
///     - Divider text
/// - padding: _`Padding`_
///     - Divider margin (it's `Padding` because `Margin` isn't ideal)
///     - *Default*:
///         - `Padding::new(1, 1, 1, 1)`
/// - title_indexes: _`[u8; 2]`_
///     - The indexes of the 2 titles in `Rule.titles` to draw the divider between
///     - An out-of-bounds error will only result in the divider not being rendered
///     - Default:
///         - `[0, 1]`
/// - render: _`bool`_
///     - Determines whether the divider should be rendered
///     - Default:
///         - `true`
/// ```
/// let divider = Divider::new()
///     .text("<->")
///     .margin(Padding::new(1, 1, 1, 1))
///     .fg_solid(Color::Gray.into());
///
/// ```
#[derive(Debug)]
pub struct Divider {
    pub text: Line<'static>,
    pub margin: Padding,
    pub title_indexes: [u8; 2],
    pub render: bool,
}
impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}
impl Divider {
    /// Creates a new `Divider` instance
    pub fn new() -> Self {
        Self {
            text: Line::default(),
            margin: Padding::new(0, 0, 0, 0),
            title_indexes: [1, 2],
            render: true,
        }
    }
    /// Disables rendering of the divider.
    pub fn disabled(mut self) -> Self {
        self.render = false;
        self
    }
    /// Enables rendering of the divider.
    pub fn enabled(mut self) -> Self {
        self.render = true;
        self
    }
    /// Sets the indexes for the titles
    /// #### Parameters:
    /// 1. Index of 1st title
    /// 1. Index of 2nd title
    /// ```rust
    /// Divider::new()
    ///     .title_indexes(1, 2) --> title_indexes[0, 1]
    /// ```
    pub fn title_indexes(
        mut self,
        i1: u8,
        i2: u8,
    ) -> Self {
        self.title_indexes[0] = i1;
        self.title_indexes[1] = i2;
        self
    }

    /// Sets the solid foreground color
    /// Leave default if you want to use the rule's styling
    /// **Accepts:**
    /// `ratatui::style::Color`
    /// ```rust
    /// Divider::new().fg_solid(Color::Red.into());
    /// ```
    pub fn fg_solid(mut self, c: Color) -> Self {
        self.text
            .style
            .fg = Some(c);
        self
    }

    /// Sets a gradient for the foreground
    /// Leave default if you want to use the rule's styling
    /// **Accepts:**
    /// Any `colorgrad` gradient
    /// ```rust
    /// Divider::new().fg_gradient(colorgrad::preset::warm());
    /// ```
    pub fn fg_gradient<T: Gradient>(
        mut self,
        g: T,
    ) -> Self {
        self.text = add_gradient_fg(self.text, &g);
        self
    }
    /// Sets a solid background
    /// Leave default if you want to use the rule's styling
    /// **Accepts:** `ratatui::style::Color`
    /// ```rust
    /// Divider::new().bg_solid(Color::White.into());
    /// ```
    pub fn bg_solid(mut self, c: Color) -> Self {
        self.text
            .style
            .bg = Some(c);
        self
    }

    /// Sets a gradient for the background
    /// Leave default if you want to use the rule's styling
    /// **Accepts:**
    /// Any `colorgrad` gradient
    /// ```rust
    /// Divider::new().bg_gradient(colorgrad::preset::warm());
    /// ```
    pub fn bg_gradient<T: Gradient>(
        mut self,
        g: T,
    ) -> Self {
        self.text = add_gradient_bg(self.text, &g);
        self
    }

    /// Sets the divider style
    /// **Accepts:**
    /// `ratatui::style::Style`
    /// ```rust
    /// Divider::new().style(Style::new().bold());
    /// ```
    pub fn style(mut self, style: Style) -> Self {
        self.text.style = self
            .text
            .style
            .patch(style);
        self
    }
    /// Sets the divider text
    /// **Accepts:**
    /// `Into<Line>`
    /// ```rust
    /// Divider::new().text("<$>");
    /// ```
    pub fn text<T: Into<Line<'static>>>(
        mut self,
        text: T,
    ) -> Self {
        self.text = text.into();
        self
    }
    /// Sets the margin (padding)
    /// **Accepts:**
    /// `Padding`
    /// ```rust
    /// Divider::new().margin(Padding::new(1, 1, 1, 1));
    /// ```
    pub fn margin(mut self, margin: Padding) -> Self {
        self.margin = margin;
        self
    }

    /// Sets the top margin
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Divider::new().margin_top(1);
    /// ```
    pub fn margin_top(mut self, margin: u16) -> Self {
        self.margin.top = margin;
        self
    }

    /// Sets the left margin
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Divider::new().margin_left(1);
    /// ```
    pub fn margin_left(mut self, margin: u16) -> Self {
        self.margin
            .left = margin;
        self
    }

    /// Sets the right margin
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Divider::new().margin_right(1);
    /// ```
    pub fn margin_right(
        mut self,
        margin: u16,
    ) -> Self {
        self.margin
            .right = margin;
        self
    }

    /// Sets the bottom margin
    /// **Accepts:**
    /// `u16`
    /// ```rust
    /// Divider::new().margin_bottom(1);
    /// ```
    pub fn margin_bottom(
        mut self,
        margin: u16,
    ) -> Self {
        self.margin
            .bottom = margin;
        self
    }
}

/// controls rule orientation
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Hash, Copy)]
pub enum Orientation {
    Vertical,
    Horizontal,
}

/// Vertical version of the Alignment enum
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Hash, Copy)]
pub enum VerticalAlignment {
    Top,
    Center,
    Bottom,
}
pub trait RawSpans {
    fn raw_spans<'a>(self) -> Vec<Span<'a>>;
}
impl RawSpans for String {
    fn raw_spans<'a>(self) -> Vec<Span<'a>> {
        create_raw_spans(self)
    }
}
impl RawSpans for &'static str {
    fn raw_spans<'a>(self) -> Vec<Span<'a>> {
        create_raw_spans(self)
    }
}
