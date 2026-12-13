//! The Commander view (Settings › Layout, the View menu, the command palette): the two-pane way of working of the orthodox file
//! managers. Each tab opens with two panes, each with its own path above it; a bar of function keys sits under the list; and the
//! function keys do what they do there: F3 view, F4 edit, F5 copy and F6 move into the other pane, F7 new folder, F8 delete,
//! Shift+F6 rename, Tab to the other pane. Off by default: Explorer's keys (F5 refresh, F6 switch pane) stay until it is turned on.

use gpui_kit::assets::IconName as L;
use gpui_kit::component::h_flex;
use gpui_kit::*;

use crate::actions::*;
use crate::theme::{self, Palette};

/// The keys of the Commander view, bound in the file list over the built-in ones while it is on (`actions::bind`): (keys, command).
pub fn keys() -> Vec<(&'static str, Box<dyn Action>)> {
    vec![
        ("f3", Box::new(ViewFile)),
        ("f4", Box::new(EditFiles)),
        ("f5", Box::new(CopyToOtherPane)),
        ("f6", Box::new(MoveToOtherPane)),
        ("shift-f6", Box::new(RenameItem)),
        ("f7", Box::new(NewFolder)),
        ("f8", Box::new(DeleteItems)),
        ("tab", Box::new(SwitchPane)),
    ]
}

/// The bar of function keys under the list: each button runs its command in the pane that has the keyboard, as its key does.
pub fn fkey_bar(p: &Palette) -> AnyElement {
    let buttons: [(&'static str, &'static str, L, fn() -> Box<dyn Action>); 6] = [
        ("F3", "Görüntüle", L::Eye, || Box::new(ViewFile)),
        ("F4", "Düzenle", L::Pencil, || Box::new(EditFiles)),
        ("F5", "Kopyala", L::Copy, || Box::new(CopyToOtherPane)),
        ("F6", "Taşı", L::FolderInput, || Box::new(MoveToOtherPane)),
        ("F7", "Yeni klasör", L::FolderPlus, || Box::new(NewFolder)),
        ("F8", "Sil", L::Trash, || Box::new(DeleteItems)),
    ];
    let mut bar = h_flex().flex_shrink_0().w_full().gap_1().px_1().py_1().border_t_1().border_color(p.divider).text_xs();
    for (i, (key, label, icon, action)) in buttons.into_iter().enumerate() {
        bar = bar.child(
            h_flex()
                .id(("commander-fkey", i))
                .flex_1()
                .min_w_0()
                .justify_center()
                .gap_1()
                .h(px(24.))
                .rounded(theme::RADIUS_SM)
                .cursor_pointer()
                .text_color(p.text_secondary)
                .hover(|s| s.bg(p.hover))
                .active(|s| s.bg(p.pressed))
                .child(div().font_weight(FontWeight::SEMIBOLD).text_color(p.accent).child(key))
                .child(gpui_kit::component::Icon::new(icon).size(px(12.)))
                .child(div().truncate().child(crate::i18n::t(label)))
                // (the click leaves the keyboard where it was: the command goes to the pane that has it, as the key would)
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(move |_, window, cx| window.dispatch_action(action(), cx)),
        );
    }
    bar.into_any_element()
}
