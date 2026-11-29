//! The window, drawn with GPUI.

pub mod chat;
pub mod composer;
pub mod dialogs;
pub mod edit_bot;
pub mod group;
pub mod group_dialogs;
pub mod markdown_view;
pub mod motion;
pub mod queue;
pub mod root;
pub mod selectable;
pub mod screen;
pub mod side_panel;
pub mod state;
pub mod theme;
pub mod tool_card;
pub mod widgets;

#[cfg(feature = "devtools")]
pub mod devtools;

#[cfg(test)]
mod tests;
