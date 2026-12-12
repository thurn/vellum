//! The manual table directory and its two entry forms. The lobby owns
//! the saved list, connection errors and the choice of transport.

use game_manual::features::lobby::{EntryMessage, Message as LobbyMessage};
use game_manual::screens::table_entries::{EntryMode, INVITE, NAME};
use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Action, Element, row, text};
use kit_ui::widgets::amethyst::{self, Card, preferences};
use kit_ui::widgets::icons;
use vellum_messages::Msg;

use super::super::keys::can_host;
use super::super::menu::{MenuAction, Page};
use super::{Inputs, Message};

fn reason(detail: &str) -> Element {
    text(detail)
        .style(type_style::AMETHYST_HELP)
        .color(color::AMETHYST_HEADING)
        .min_width(0.0)
        .shrink(0.0)
}

pub(super) fn tables(card: Card, input: &Inputs) -> Element {
    let say = |message: Msg| input.words.format(&message);
    let form_link = |mode| {
        let page = Page::TableForm(mode);
        card.action(&say(page.title()))
            .on_press(Message::Menu(MenuAction::Visit(page)))
    };
    let entries = input.entries;
    let manual = preferences::heading(icons::GLOBE, &say(Msg::table_entry_manual()), [])
        .gap(space::M)
        .children(can_host(input.column.is_some()).then(|| form_link(EntryMode::Host)))
        .child(form_link(EntryMode::Join))
        .child(
            card.action(&say(Msg::table_entry_solo_table()))
                .on_press(LobbyMessage::Entry(EntryMessage::Solo)),
        )
        .child(
            card.action(&say(Msg::table_entry_play_ai()))
                .on_press(LobbyMessage::Entry(EntryMessage::Ai)),
        );
    let mut body = card
        .body()
        .gap(space::L)
        .children(entries.error.as_deref().map(reason))
        .child(manual);
    body.style.padding[0] = 0.0;
    if !entries.saved.is_empty() || entries.saved_error.is_some() {
        let rows = entries.saved.iter().map(|table| {
            let names = match &table.guest {
                Some(guest) => say(Msg::table_entry_saved_names(
                    table.host.as_str(),
                    guest.as_str(),
                )),
                None => table.host.clone(),
            };
            let control = if let Some(error) = &table.unreadable {
                reason(&input.words.format(error))
            } else {
                card.action(&say(Msg::table_entry_resume()))
                    .height(size::AMETHYST_TARGET)
                    .radius(size::AMETHYST_FIELD_RADIUS)
                    .style(type_style::AMETHYST_CAPTION)
                    .on_press(LobbyMessage::Entry(EntryMessage::Resume(table.id.clone())))
            };
            card.row(&names, control).name(&names)
        });
        body = body.child(preferences::heading(
            icons::BOOK,
            &say(Msg::table_entry_saved()),
            rows.chain(entries.saved_error.as_deref().map(reason)),
        ));
    }
    body
}

pub(super) fn form(card: Card, input: &Inputs, mode: EntryMode) -> Element {
    let say = |message: Msg| input.words.format(&message);
    let field = |label, id| card.row(&say(label), amethyst::text_field(id, &input.fields.get(id)));
    let name = input.fields.get(NAME).text.trim().to_owned();
    let invite = input.fields.get(INVITE).text.trim().to_owned();
    let (submit, option) = match mode {
        EntryMode::Host => (
            Msg::table_entry_host(),
            card.preference_toggle(
                &say(Msg::table_entry_local_only()),
                input.entries.local_only,
                None,
                Action::new(LobbyMessage::Entry(EntryMessage::LocalOnly)),
            ),
        ),
        EntryMode::Join => (
            Msg::table_entry_join(),
            field(Msg::table_entry_invite_code(), INVITE),
        ),
    };
    let ready = !name.is_empty() && (mode == EntryMode::Host || !invite.is_empty());
    // The keyboard can leave space for only one field. Keep the buttons
    // in the same scroll as the fields and spend any spare height on gaps.
    card.body()
        .gap(0.0)
        .child(row().grow(1.0))
        .child(field(Msg::table_entry_name(), NAME))
        .child(preferences::rule())
        .child(option)
        .children(input.entries.error.as_deref().map(reason))
        .child(row().grow(1.0).min_height(space::L))
        .child(
            card.action(&say(submit))
                .enabled(ready)
                .on_press(LobbyMessage::Entry(EntryMessage::OpenTable {
                    name,
                    invite,
                })),
        )
        .child(
            card.action(&say(Msg::table_entry_cancel()))
                .margin([space::L, 0.0, 0.0, 0.0])
                .on_press(Message::Menu(MenuAction::Back)),
        )
        .child(row().grow(1.0))
}
