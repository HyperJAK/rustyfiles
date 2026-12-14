//! "Birden çok klasör…" in the New menu: one folder for each line typed (issue 2428: "one name per line (that way you can create
//! folder names with spacing)"). New folder made one name at a time took a rename box each; here the names are typed together and
//! made in one go, then selected in the list.

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::input::TextareaState;
use gpui_kit::component::v_flex;
use gpui_kit::*;

use crate::folder_view::FolderView;
use crate::prompt::{Body, Button, Kind};
use crate::t;

/// The names in `text`, one a line: each trimmed, empty lines left out, a name given twice (in any case, as Windows compares) once.
pub(crate) fn names_per_line(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in text.lines().map(str::trim).filter(|n| !n.is_empty()) {
        if !out.iter().any(|o| o.to_lowercase() == name.to_lowercase()) {
            out.push(name.to_string());
        }
    }
    out
}

/// The box the names are typed in.
struct Names {
    input: Entity<TextareaState>,
}

impl Render for Names {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex().w_full().child(crate::text_menu::textarea(&self.input))
    }
}

/// Asks for the names and makes the folders in `dir`; `view` selects them once they are listed.
pub(crate) fn show(dir: PathBuf, view: WeakEntity<FolderView>, window: &mut Window, cx: &mut App) {
    let made: Rc<std::cell::RefCell<Option<Entity<TextareaState>>>> = Rc::default();
    let slot = made.clone();
    let body: crate::prompt::MakeBody = Box::new(move |_submit, window, cx| {
        let input = cx.new(|cx| TextareaState::new(window, cx).auto_grow(5, 12));
        input.update(cx, |s, cx| s.focus(window, cx));
        *slot.borrow_mut() = Some(input.clone());
        let (keys, enter) = (input.clone(), input.clone());
        Body {
            view: cx.new(|_| Names { input }).into(),
            has_keys: Rc::new(move |window: &Window, cx: &App| keys.read(cx).focus_handle(cx).is_focused(window)),
            enter: Rc::new(move |_first: bool, window: &mut Window, cx: &mut App| enter.update(cx, |s, cx| s.focus(window, cx))),
        }
    });
    let create = Button::new(t!("Oluştur"), Kind::Primary, move |_, _, cx| {
        let Some(input) = made.borrow().clone() else { return Ok(()) };
        let names = names_per_line(&input.read(cx).value());
        if names.is_empty() {
            return Err(t!("Her satıra bir klasör adı yazın.").to_string());
        }
        for name in &names {
            rf_core::rename::validate(name).map_err(|e| format!("{name}: {e}"))?;
        }
        let (dir, view) = (dir.clone(), view.clone());
        cx.spawn(async move |cx| {
            let made = cx
                .background_spawn(async move {
                    names
                        .iter()
                        .filter_map(|n| match rf_win::fileops::new_folder(&dir, n) {
                            Ok(p) => p.file_name().map(|f| f.to_string_lossy().into_owned()),
                            Err(e) => {
                                log::warn!("new folders: {n}: {e:#}");
                                None
                            }
                        })
                        .collect::<Vec<String>>()
                })
                .await;
            let _ = view.update(cx, |v, cx| v.select_when_listed(made, cx));
        })
        .detach();
        Ok(())
    });
    crate::prompt::show_form(t!("Birden çok klasör oluştur"), Some(t!("Her satıra bir klasör adı yazın.").to_string()), body, vec![create, Button::cancel()], window, cx);
}

#[cfg(test)]
mod tests {
    use super::names_per_line;

    /// Issue 2428: one folder a line, spaces inside a name kept, blank lines and repeats left out.
    #[test]
    fn each_line_is_one_folder_name() {
        assert_eq!(names_per_line("Photos 2026\n\n  Taxes  \r\nphotos 2026\nMusic"), ["Photos 2026", "Taxes", "Music"]);
        assert!(names_per_line(" \n\n").is_empty());
    }
}
