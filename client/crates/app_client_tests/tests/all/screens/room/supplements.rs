//! The Attraction deck and sticker sheets a player brings to a room: the command that Done sends,
//! and a draft that outlives the room's updates.

use super::{in_room, room};
use app_client::Input;
use app_client::command::SessionCommand;
use app_client::driver::Page;
use app_screens::screens::start::SupplementCatalog;
use kit_frame::frame::StateBits;
use std::sync::Arc;
use vellum_card::{AttractionCard, Lights};
use vellum_protocol::SupplementLists;

const PAGE: &str = "button \"Attractions and stickers\"";
const DONE: &str = "button \"Done\"";

const fn stand(number: &'static str, lights: u8) -> AttractionCard {
    AttractionCard {
        name: "Balloon Stand",
        set: "unf",
        number,
        lights: Lights::from_mask(lights),
    }
}

/// A guest whose deck has a use for Attractions, in a room on its page.
fn guest(limited: bool) -> Page {
    let mut page = in_room(room(1, true));
    assert!(page.try_find(PAGE).is_err(), "a deck with no use for them");
    page.give_input(Input::Supplements(Arc::new(SupplementCatalog {
        attractions: vec![stand("200a", 0b10_0010), stand("200b", 0b10_0100)],
        decks: [("legacy-doomsday".to_owned(), SupplementLists::default())].into(),
        limited: Vec::from_iter(limited.then(|| "constructed".to_owned())),
    })));
    page.still();
    page
}

fn press(page: &mut Page, name: &str) {
    page.press(&format!("button \"{name}\""));
    page.still();
}

#[test]
fn a_draft_outlives_a_room_update_and_done_submits_the_printing_chosen() {
    let mut page = guest(true);
    page.press(PAGE);
    page.still();
    press(&mut page, "Balloon Stand");
    press(&mut page, "Add Balloon Stand (3, 6)");
    assert!(page.find(DONE).states().has(StateBits::DISABLED));
    // The host hears of another player meanwhile.
    page.give_input(Input::Room(room(1, true)));
    page.still();
    press(&mut page, "Add Balloon Stand (3, 6)");
    press(&mut page, "Add Balloon Stand (2, 6)");
    assert_eq!(page.take_commands(), []);
    page.press(DONE);
    page.still();
    assert_eq!(
        page.take_commands(),
        [SessionCommand::PickSupplement(Some(SupplementLists {
            attractions: vec![(2, "unf:200b".to_owned()), (1, "unf:200a".to_owned())],
            sticker_sheets: Vec::new(),
        }))]
    );
}

#[test]
fn another_printing_replaces_the_first_in_a_constructed_deck() {
    let mut page = guest(false);
    page.press(PAGE);
    page.still();
    press(&mut page, "Balloon Stand");
    press(&mut page, "Add Balloon Stand (3, 6)");
    press(&mut page, "Add Balloon Stand (2, 6)");
    assert!(page.try_find("button \"1 Attraction\"").is_ok());
    // Done says nothing to the host when nothing changed, so a ready guest stays ready.
    press(&mut page, "Remove Balloon Stand (2, 6)");
    page.press(DONE);
    page.still();
    assert_eq!(page.take_commands(), []);
}
