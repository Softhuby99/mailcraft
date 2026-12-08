//! Find related, as Outlook's: the conversation a message is in, or everything from its sender,
//! searched for in every folder. The same items in the message's right-click menu and behind
//! Home's Find related button.

use super::*;

/// The searches for what's related to `m`, each item a search of every folder shown in the box.
pub(crate) fn find_related_items(ui: &mut Ui, m: &Summary, acts: &mut Vec<Action>) {
    let topic = mailcraft_engine::model::thread::base_subject(&m.subject);
    let searches = [
        ("Messages in this conversation", format!("subject:\"{}\"", topic.replace('"', ""))),
        ("Messages from sender", format!("from:{}", m.from.email)),
    ];
    for (label, query) in searches {
        if ui.button(tl!(label)).clicked() {
            acts.push(Action::Search(query));
            ui.close();
        }
    }
    // Everything with the sender, of every kind (issue #178).
    if ui.button(tl!("Everything with sender…")).clicked() {
        acts.push(Action::Person(m.from.email.clone()));
        ui.close();
    }
}
