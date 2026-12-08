//! Deleting for good asks first (File › Options › Mail › Ask before deleting for good), from a
//! row's own Delete button in Deleted Items too: it deleted the message unasked.

use super::*;
use egui::accesskit::Role;

const SIZE: egui::Vec2 = egui::vec2(1280.0, 800.0);

/// The first three Inbox messages moved to Deleted Items: its path.
fn three_deleted(a: &mut MailApp) -> String {
    for k in a.session.row_keys().into_iter().take(3) {
        a.run("list.select", json!({"key": k.to_id()}));
        a.run("mail.delete", json!({}));
    }
    a.session.account("sample").and_then(|acc| acc.folder(mailcraft_engine::model::FolderRole::Trash)).map(|f| f.path.clone()).expect("Deleted Items")
}

/// The first row's own Delete button, shown under the pointer.
fn first_rows_delete(ctx: &egui::Context, a: &mut MailApp) -> egui::Pos2 {
    let rows: Vec<egui::Rect> = named(ctx, a, SIZE).into_iter().filter(|n| n.role == Role::ListItem).filter_map(|n| n.rect).collect();
    let first = rows.iter().min_by(|x, y| x.min.y.total_cmp(&y.min.y)).copied().expect("a row");
    frame(ctx, a, vec![Event::PointerMoved(first.center())]);
    let at = named(ctx, a, SIZE)
        .iter()
        .filter(|n| n.role == Role::Button && n.label.as_deref() == Some("Delete"))
        .filter_map(Named::centre)
        .find(|c| first.contains(*c));
    at.expect("its Delete button")
}

#[test]
fn a_rows_delete_in_deleted_items_asks_first() {
    let (mut a, _) = app("delete-row-asks");
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    frame(&ctx, &mut a, vec![]);
    let trash = three_deleted(&mut a);
    a.run("folder.open", json!({"account": "sample", "folder": trash}));
    frame(&ctx, &mut a, vec![]);
    let target = a.session.row_keys().first().cloned().expect("in Deleted Items");
    let at = first_rows_delete(&ctx, &mut a);
    click(&ctx, &mut a, at);
    assert!(matches!(&a.ui.dialog, Some(Dialog::ConfirmDelete { count: 1, one: Some(k) }) if *k == target), "asked: {:?}", a.ui.dialog);
    assert!(a.session.row_keys().contains(&target), "not deleted yet");
    // Its Delete: that message alone, for good.
    frame(&ctx, &mut a, vec![]);
    // The question's own (not the ribbon's or a row's).
    let id = egui::Id::unique(("dialog", std::mem::discriminant(a.ui.dialog.as_ref().unwrap())));
    let question = ctx.memory(|m| m.area_rect(id)).expect("the question");
    let ok = named(&ctx, &mut a, SIZE)
        .iter()
        .filter(|n| n.role == Role::Button && n.label.as_deref() == Some("Delete"))
        .filter_map(Named::centre)
        .find(|c| question.contains(*c));
    click(&ctx, &mut a, ok.expect("the question's Delete"));
    frame(&ctx, &mut a, vec![]);
    assert!(a.ui.dialog.is_none());
    assert!(!a.session.row_keys().contains(&target), "deleted");
    assert_eq!(a.session.row_keys().len(), 2, "the others stay");
    // Not asked once the setting is off.
    a.run("view.confirmDelete", json!({"on": false}));
    let at = first_rows_delete(&ctx, &mut a);
    click(&ctx, &mut a, at);
    frame(&ctx, &mut a, vec![]);
    assert!(a.ui.dialog.is_none() && a.session.row_keys().len() == 1, "deleted unasked, as set");
}

/// How many messages a folder of the sample account holds, as kept on disk.
fn held(a: &MailApp, folder: &str) -> usize {
    a.session.store.as_ref().and_then(|s| s.load_folder("sample", folder).ok()).map_or(0, |f| f.messages.len())
}

/// Ctrl+Delete deletes the selected mail for good, not into Deleted Items: asked first, as
/// deleting from Deleted Items is, and unasked once the setting is off. Typing, it's the text
/// box's (the next word deleted), not the mail's.
#[test]
fn ctrl_delete_deletes_for_good_and_asks_first() {
    let (mut a, _) = app("delete-ctrl-for-good");
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    frame(&ctx, &mut a, vec![]);
    let trash = a
        .session
        .account("sample")
        .and_then(|acc| acc.folder(mailcraft_engine::model::FolderRole::Trash))
        .map(|f| f.path.clone())
        .expect("Deleted Items");
    let in_trash = held(&a, &trash);
    let target = a.session.row_keys().first().cloned().expect("a message in the Inbox");
    a.run("list.select", json!({"key": target.to_id()}));
    frame(&ctx, &mut a, vec![key(Key::Delete, Modifiers::COMMAND)]);
    assert!(matches!(&a.ui.dialog, Some(Dialog::ConfirmDelete { count: 1, one: None })), "asked: {:?}", a.ui.dialog);
    assert!(a.session.row_keys().contains(&target), "not deleted yet");
    // The question's Delete: gone for good, not into Deleted Items.
    frame(&ctx, &mut a, vec![]);
    let id = egui::Id::unique(("dialog", std::mem::discriminant(a.ui.dialog.as_ref().unwrap())));
    let question = ctx.memory(|m| m.area_rect(id)).expect("the question");
    let ok = named(&ctx, &mut a, SIZE)
        .iter()
        .filter(|n| n.role == Role::Button && n.label.as_deref() == Some("Delete"))
        .filter_map(Named::centre)
        .find(|c| question.contains(*c));
    click(&ctx, &mut a, ok.expect("the question's Delete"));
    frame(&ctx, &mut a, vec![]);
    assert!(a.ui.dialog.is_none());
    assert!(!a.session.row_keys().contains(&target), "deleted");
    assert_eq!(held(&a, &trash), in_trash, "not moved into Deleted Items");

    // Not asked once the setting is off.
    a.run("view.confirmDelete", json!({"on": false}));
    let next = a.session.row_keys().first().cloned().expect("another message");
    a.run("list.select", json!({"key": next.to_id()}));
    frame(&ctx, &mut a, vec![key(Key::Delete, Modifiers::COMMAND)]);
    assert!(a.ui.dialog.is_none(), "unasked, as set");
    assert!(!a.session.row_keys().contains(&next), "deleted at once");
    assert_eq!(held(&a, &trash), in_trash, "for good, as before");

    // A new message's To box has the keyboard: Ctrl+Delete edits its text.
    let left = a.session.row_keys().first().cloned().expect("a message left");
    a.run("list.select", json!({"key": left.to_id()}));
    frame(&ctx, &mut a, vec![key(Key::N, Modifiers::COMMAND)]);
    frame(&ctx, &mut a, vec![]);
    assert!(ctx.text_edit_focused(), "the To box has the keyboard");
    let n = a.session.list.len();
    frame(&ctx, &mut a, vec![key(Key::Delete, Modifiers::COMMAND)]);
    assert_eq!(a.session.list.len(), n, "no mail deleted while typing");
}

/// Asked from the keyboard, answered from it: Enter after Ctrl+Delete deletes for good (the red
/// Delete took a click or Tab); Esc leaves the mail as it was.
#[test]
fn enter_answers_ctrl_delete() {
    let (mut a, _) = app("delete-ctrl-enter");
    let ctx = egui::Context::default();
    frame(&ctx, &mut a, vec![]);
    let target = a.session.row_keys().first().cloned().expect("a message in the Inbox");
    a.run("list.select", json!({"key": target.to_id()}));
    frame(&ctx, &mut a, vec![key(Key::Delete, Modifiers::COMMAND)]);
    assert!(matches!(a.ui.dialog, Some(Dialog::ConfirmDelete { .. })), "asked");
    frame(&ctx, &mut a, vec![key(Key::Escape, Modifiers::NONE)]);
    assert!(a.ui.dialog.is_none() && a.session.row_keys().contains(&target), "Esc: nothing deleted");

    a.run("list.select", json!({"key": target.to_id()}));
    frame(&ctx, &mut a, vec![key(Key::Delete, Modifiers::COMMAND)]);
    assert!(matches!(a.ui.dialog, Some(Dialog::ConfirmDelete { .. })), "asked again");
    frame(&ctx, &mut a, vec![key(Key::Enter, Modifiers::NONE)]);
    frame(&ctx, &mut a, vec![]);
    assert!(a.ui.dialog.is_none(), "answered");
    assert!(!a.session.row_keys().contains(&target), "Enter deleted it");
}

/// Shift+Delete, as Outlook has it, deletes the selected mail for good as Ctrl+Delete does:
/// several messages at once, asked once, Enter answering. Typing, it's the text box's (cut).
#[test]
fn shift_delete_deletes_several_for_good() {
    let (mut a, _) = app("delete-shift-several");
    let ctx = egui::Context::default();
    frame(&ctx, &mut a, vec![]);
    let trash = a
        .session
        .account("sample")
        .and_then(|acc| acc.folder(mailcraft_engine::model::FolderRole::Trash))
        .map(|f| f.path.clone())
        .expect("Deleted Items");
    let in_trash = held(&a, &trash);
    let rows = a.session.row_keys();
    let (first, second) = (rows.first().cloned().expect("a message"), rows.get(1).cloned().expect("a second message"));
    a.run("list.select", json!({"key": first.to_id()}));
    a.run("list.select", json!({"key": second.to_id(), "add": true}));
    frame(&ctx, &mut a, vec![key(Key::Delete, Modifiers::SHIFT)]);
    assert!(matches!(a.ui.dialog, Some(Dialog::ConfirmDelete { count, one: None }) if count >= 2), "asked once, for both: {:?}", a.ui.dialog);
    assert!(a.session.row_keys().contains(&first) && a.session.row_keys().contains(&second), "not deleted yet");
    frame(&ctx, &mut a, vec![key(Key::Enter, Modifiers::NONE)]);
    frame(&ctx, &mut a, vec![]);
    assert!(a.ui.dialog.is_none(), "answered");
    let left = a.session.row_keys();
    assert!(!left.contains(&first) && !left.contains(&second), "both deleted");
    assert_eq!(held(&a, &trash), in_trash, "not moved into Deleted Items");

    // A new message's To box has the keyboard: Shift+Delete cuts there.
    let still = left.first().cloned().expect("a message left");
    a.run("list.select", json!({"key": still.to_id()}));
    frame(&ctx, &mut a, vec![key(Key::N, Modifiers::COMMAND)]);
    frame(&ctx, &mut a, vec![]);
    assert!(ctx.text_edit_focused(), "the To box has the keyboard");
    let n = a.session.list.len();
    frame(&ctx, &mut a, vec![key(Key::Delete, Modifiers::SHIFT)]);
    assert!(a.ui.dialog.is_none() && a.session.list.len() == n, "no mail deleted while typing");
}
