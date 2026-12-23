/// ### _`gen_main!`_
/// Generates a standard `main` function boilerplate for Ratatui applications, handling terminal initialization, running the app loop, and terminal restoration.
/// ##### Accepts:
/// `()`
/// ```rust
/// gen_main!();
/// ```
#[cfg(feature = "utils")]
#[macro_export]
macro_rules! gen_main {
    () => {
        fn main() -> io::Result<()> {
            let mut terminal = ratatui::init();
            let app_result = run(&mut terminal);
            ratatui::restore();
            app_result
        }
    };
}

/// ### _`gen_example_code!`_
/// Generates a complete set of boilerplate code for examples, including imports, the execution function block, and the `main` entry point.  
/// **Accepts:**
/// `$fun:item` (A function definition item representing the app run logic)
/// ```rust
/// gen_example_code! {
///     fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
///         Ok(())
///     }
/// }
/// ```
#[cfg(feature = "utils")]
#[macro_export]
macro_rules! gen_example_code {
    ($fun:item) => {
        tui_rule::gen_use!();
        tui_rule::gen_run!($fun);
        tui_rule::gen_main!();
    };
}

/// ### _`gen_run!`_
/// Wraps and outputs the provided function item for example execution setups.  
/// **Accepts:**
/// `$fun:item` (Function item)
/// ```rust
/// gen_run! {
///     fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
///         Ok(())
///     }
/// }
/// ```
#[cfg(feature = "utils")]
#[macro_export]
macro_rules! gen_run {
    ($fun:item) => {
        $fun
    };
}

/// ### _`gen_use!`_
/// Automatically brings common Ratatui, crossterm, gradient, standard library, and crate-level modules into scope for examples
/// **Accepts:**
/// `()`
/// ```rust
/// gen_use!();
/// ```
#[cfg(feature = "utils")]
#[macro_export]
macro_rules! gen_use {
    () => {
        use colorgrad::Gradient;
        use crossterm::event::{
            self, Event, KeyCode, KeyEvent,
            KeyEventKind,
        };
        use ratatui::{
            DefaultTerminal, Frame,
            buffer::Buffer,
            layout::{
                Constraint, Direction,
                HorizontalAlignment, Layout, Rect,
            },
            prelude::{Alignment, Color, Style},
            style::Stylize,
            text::Line,
            widgets::{Block, Padding, Widget},
        };
        use std::{io, rc::Rc};
        use tui_rule::prelude::*;
        use tui_rule::*;
    };
}
