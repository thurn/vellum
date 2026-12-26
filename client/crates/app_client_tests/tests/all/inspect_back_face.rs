//! The back face that the inspector shows beside a front face that can transform.

use app_client::Input;
use glam::Vec2;
use kit_frame::frame::Role;
use kit_probe::agent::{Context, reachable::reachable, text_overlap::text_overlap};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Button, Insets, Modifiers, Pointer, PointerKind, PointerPhase, Size};
use vellum_card_records::{TokenMakers, card_records_among};
use vellum_protocol::protocol::{CardType, Side, ZoneName};

use crate::common::MS;
use crate::inspect::{hover, page, page_sized, table};
use crate::notices::{client, scripted, turn};

const BACK: &str = "region \"Transforms Into: Consuming Sepulcher\"";

fn context(size: Size) -> Context {
    Context {
        size_class: crate::REGULAR,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        audit: crate::test_data::data().audit,
        size,
        safe_area: Insets::default(),
        at: 0,
    }
}

/// The generic checks see that the panels fit, not which face stands beside which. A modal
/// double-faced card does not transform, so it has no second panel.
#[test]
fn a_front_face_that_can_transform_shows_the_back_face_beside_it() {
    let mut view = table();
    let blade = view.card(ZoneName::Battlefield, Side::YOU, "Tithing Blade");
    blade.types = vec![CardType::Artifact];
    blade.other_face = Some("Consuming Sepulcher".to_owned());
    let blade = blade.slot;
    let held = view.card(ZoneName::Hand, Side::YOU, "Tithing Blade");
    held.other_face = Some("Consuming Sepulcher".to_owned());
    let held = held.slot;
    let modal = view.card(ZoneName::Battlefield, Side::YOU, "Fell the Profane");
    modal.types = vec![CardType::Creature];
    modal.other_face = Some("Fell Mire".to_owned());
    let modal = modal.slot;
    let mut page = page(&view);
    for slot in [blade, held] {
        hover(&mut page, &format!("card #{}", slot.0));
        page.still();
        page.find(BACK);
        page.find("text \"Transforms Into\"");
    }
    hover(&mut page, &format!("card #{}", modal.0));
    page.find("region \"Fell the Profane, inspected\"");
    assert!(page.try_find("text \"Transforms Into\"").is_err());
}

/// The hand fan stands under the phase stops and the viewer's life, where a back face on the
/// card's bottom edge would hide some of the stops and print over the life. A short hand stands
/// near the middle of the window and a long one reaches further out.
#[test]
fn the_back_face_of_a_hand_card_hides_no_phase_stop_or_life() {
    for held in 1..=8 {
        hover_each_of_a_hand(held);
    }
}

fn hover_each_of_a_hand(count: usize) {
    let mut view = table();
    let held: Vec<_> = (0..count)
        .map(|_| {
            let card = view.card(ZoneName::Hand, Side::YOU, "Tithing Blade");
            card.other_face = Some("Consuming Sepulcher".to_owned());
            card.slot
        })
        .collect();
    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut page = page_sized(&view, size);
    for slot in held {
        hover(&mut page, &format!("card #{}", slot.0));
        page.still();
        page.find(BACK);
        let context = context(size);
        let mut faults = reachable(page.frame(), &context);
        faults.extend(text_overlap(page.frame(), &context));
        assert!(
            faults.is_empty(),
            "{count} held, card #{}: {faults:?}",
            slot.0
        );
    }
}

/// The turn banner stands down for the back face from the first frame that shows it. The panel
/// follows the card by an anchor, which a later pass of the same frame places, so the banner
/// once crossed it for one frame. A page draws only settled frames, so this steps a client.
#[test]
fn the_turn_banner_never_crosses_the_back_face() {
    let mut target = None;
    let [start, after] = scripted(vec![vec![turn(Side::OPPONENT)]], |update| {
        let card = (update.view.objects.iter_mut())
            .filter(|object| object.zone == ZoneName::Hand && object.owner == Side::YOU)
            // Near enough the middle that its back face rises above the phase stops.
            .nth(1)
            .expect("a second card in hand");
        card.name = Some("Tithing Blade".to_owned());
        card.other_face = Some("Consuming Sepulcher".to_owned());
        target = Some(card.slot);
    });
    let (mut client, steps) = client([start, after]);
    client.handle(Input::Cards(Box::new(card_records_among(
        ["Tithing Blade", "Consuming Sepulcher"],
        TokenMakers::NONE,
    ))));
    let slot = target.expect("the held card");
    let (from, to) = steps[0];
    let mid = from + (to - from) / 2;
    let frame = client.frame(mid);
    let card = (frame.resolved.iter())
        .find(|element| element.role == Role::Card && element.id.0 == u32::from(slot.0))
        .expect("the held card is drawn");
    let position = (card.corners[0] + card.corners[2]) / 2.0;
    client.handle(Input::Device(DeviceInput::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase: PointerPhase::Move,
        position,
        button: Button::Primary,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    })));
    let mut shown = 0;
    for step in 1..=8 {
        let frame = client.frame(mid + step * MS);
        let drawn = |words: &str| {
            (frame.resolved.iter()).any(|element| frame.name(element.name) == words)
        };
        if !drawn("Transforms Into") {
            continue;
        }
        shown += 1;
        assert!(!drawn("Opponent's Turn"), "frame {step} draws both");
    }
    assert!(shown > 0, "hovering the card shows its back face");
}
