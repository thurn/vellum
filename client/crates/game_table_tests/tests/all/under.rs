//! Cards that lie under a permanent in its row, to its left. Linked exile and attachments
//! take separate strips. And the rows that are laid from their left end.

use game_table::profiles::Profile;
use game_table::table::Place;
use game_table::table::{Camera, Placement, Scroll, Window, place};
use kit_ui::input::{Insets, Size};
use vellum_protocol::protocol::{
    CardType, ExileStatus, Facing, ObjectId, PlayerView, RowName, Side, ZoneName,
};
use vellum_protocol::testing::ViewBuilder;

use crate::reference;

fn placed(view: &PlayerView) -> Placement {
    let window = Window {
        keyboard: 0.0,
        size_class: None,
        size: Size {
            width: 1440.0,
            height: 900.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    };
    let data = crate::test_data::data();
    let profile = Profile::for_window(&data.profiles, window);
    let camera = Camera::fit(profile.data().table.camera, window);
    place(
        view,
        &[],
        &reference(),
        &camera,
        &Scroll::default(),
        &data.verbs.lift,
    )
}

/// On a phone, a card beside the permanent it merged with looks like a second creature with a
/// power and toughness of its own. No generic check can tell that it is not one.
#[test]
fn a_narrow_window_shows_only_a_strip_of_a_merged_card() {
    let mut builder = ViewBuilder::sample();
    let host = creature(&mut builder, Side::YOU, "Gemrazer");
    let under = {
        let card = builder.card(ZoneName::Merged, Side::YOU, "Blood Artist");
        card.part_of = Some(host);
        card.slot
    };
    let window = Window {
        keyboard: 0.0,
        size_class: None,
        size: Size {
            width: 393.0,
            height: 852.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    };
    let data = crate::test_data::data();
    let layout = Profile::for_window(&data.profiles, window).seated_layout(2, Side::OPPONENT);
    let placement = place(
        &builder.build(),
        &[],
        &layout,
        &Camera::fit(layout.camera, window),
        &Scroll::default(),
        &data.verbs.lift,
    );
    let x = |slot| placement.get(slot).expect("a place").pose.position.x;
    let strip = x(host) - x(under);
    assert!(
        0.0 < strip && strip < data.card.width / 2.0,
        "{strip} mm of the card shows"
    );
}

fn creature(builder: &mut ViewBuilder, side: Side, name: &str) -> ObjectId {
    let card = builder.card(ZoneName::Battlefield, side, name);
    card.types = vec![CardType::Creature];
    card.slot
}

#[test]
fn held_and_attached_cards_lie_under_their_permanent_in_its_row() {
    let mut builder = ViewBuilder::sample();
    let host = creature(&mut builder, Side::YOU, "Fiend Hunter");
    let held = {
        let card = builder.card(ZoneName::Exile, Side::OPPONENT, "Geist of the Moors");
        card.exiled_with = Some(host);
        card.slot
    };
    // The opponent's Aura on the viewer's creature lies on the viewer's side, with the
    // creature.
    let aura = {
        let card = builder.card(ZoneName::Battlefield, Side::OPPONENT, "Pacifism");
        card.types = vec![CardType::Enchantment];
        card.attached_to = Some(host);
        card.slot
    };
    let view = builder.build();
    let placement = placed(&view);
    let rest = |slot| placement.get(slot).expect("every card has a place");
    let row = Place::Card {
        zone: ZoneName::Battlefield,
        side: Side::YOU,
        row: Some(RowName::Creatures),
    };
    assert_eq!(rest(host).place, row);
    assert_eq!(rest(aura).place, row);
    assert_eq!(
        rest(held).place,
        Place::Card {
            zone: ZoneName::Exile,
            side: Side::YOU,
            row: Some(RowName::Creatures),
        }
    );
    let x = |slot| rest(slot).pose.position.x;
    assert!(x(held) < x(host), "the held card peeks out to the left");
    assert!(x(aura) < x(held), "the Aura peeks out past the held card");
    let z = |slot| rest(slot).pose.position.z;
    assert!(z(held) < z(host) && z(aura) < z(host), "both lie under it");
}

/// The generic interface checks accept an Aura that stands alone in its controller's row, so
/// only its place beside the land shows whether a player can tell which land is enchanted.
#[test]
fn an_aura_on_a_land_lies_under_that_land_whoever_controls_it() {
    for side in [Side::YOU, Side::OPPONENT] {
        for caster in [Side::YOU, Side::OPPONENT] {
            let mut builder = ViewBuilder::sample();
            let [enchanted, other] = [(); 2].map(|()| {
                let card = builder.card(ZoneName::Battlefield, side, "Forest");
                card.types = vec![CardType::Land];
                card.slot
            });
            let aura = {
                let card = builder.card(ZoneName::Battlefield, caster, "Wild Growth");
                card.types = vec![CardType::Enchantment];
                card.attached_to = Some(enchanted);
                card.slot
            };
            let view = builder.build();
            let placement = placed(&view);
            let rest = |slot| placement.get(slot).expect("every card has a place");
            assert_eq!(rest(aura).place, rest(enchanted).place);
            let at = |slot| rest(slot).pose.position;
            assert!(at(aura).x < at(enchanted).x, "it peeks out to the left");
            assert!(at(aura).z < at(enchanted).z, "it lies under the land");
            assert!(
                (at(other).x - at(enchanted).x).abs() > 1e-3,
                "the enchanted land stands apart from its twin"
            );
        }
    }
}

/// A card exiled face down lies face up for a viewer who knows its name, and a press reads it.
/// A narrow window's row without a touch target for each such card gathers them into one pile,
/// which opens a viewer of them all, as it does for cards exiled face up.
#[test]
fn known_cards_exiled_face_down_gather_when_a_narrow_row_cannot_show_each() {
    let window = Window {
        keyboard: 0.0,
        size_class: None,
        size: Size {
            width: 375.0,
            height: 647.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    };
    let data = crate::test_data::data();
    let layout = Profile::for_window(&data.profiles, window).seated_layout(2, Side::OPPONENT);
    for facing in [Facing::Down, Facing::Up] {
        let mut builder = ViewBuilder::new();
        let host = {
            let card = builder.card(ZoneName::Battlefield, Side::YOU, "Induced Amnesia");
            card.types = vec![CardType::Enchantment];
            card.slot
        };
        for _ in 0..7 {
            let card = builder.card(ZoneName::Exile, Side::YOU, "Island");
            card.exiled_with = Some(host);
            card.facing = facing;
        }
        let placement = place(
            &builder.build(),
            &[],
            &layout,
            &Camera::fit(layout.camera, window),
            &Scroll::default(),
            &data.verbs.lift,
        );
        assert_eq!(
            placement.rows.collapsed(Side::YOU, RowName::Others),
            Some(host),
            "seven cards exiled {facing:?}"
        );
    }
}

/// The reachability check accepts a playable card back. Only the owner can tell which
/// foretold card to play, and needs to see its face even before its first playable turn.
#[test]
fn the_owner_sees_foretold_cards_whether_playable_now_or_later() {
    let mut builder = ViewBuilder::new();
    let mut cards = Vec::new();
    for (name, later) in [("Behold the Multiverse", false), ("Mind Stone", true)] {
        let card = builder.card(ZoneName::Exile, Side::YOU, name);
        card.facing = Facing::Down;
        card.exile_status = Some(ExileStatus::Foretold);
        card.castable_from_exile_later = later;
        card.castable_from_exile = !later;
        cards.push(card.slot);
    }
    let hidden = builder.card(ZoneName::Exile, Side::OPPONENT, "Island");
    hidden.facing = Facing::Down;
    hidden.name = None;
    let back = hidden.slot;
    let placement = placed(&builder.build());
    for slot in cards {
        assert!(placement.get(slot).expect("a foretold card").pose.turn < 0.5);
    }
    assert!(
        placement
            .get(back)
            .expect("the opponent's exile pile")
            .pose
            .turn
            > 0.5
    );
}

#[test]
fn an_exiled_card_the_viewer_may_cast_is_in_their_hand_row_not_under_its_permanent() {
    let mut builder = ViewBuilder::sample();
    let host = creature(&mut builder, Side::YOU, "Azula, Cunning Usurper");
    let castable = {
        let card = builder.card(ZoneName::Exile, Side::OPPONENT, "Geist of the Moors");
        card.exiled_with = Some(host);
        card.castable_from_exile = true;
        card.slot
    };
    let held = {
        let card = builder.card(ZoneName::Exile, Side::OPPONENT, "Forest");
        card.exiled_with = Some(host);
        card.slot
    };
    let in_hand = builder.card(ZoneName::Hand, Side::YOU, "Island").slot;
    let view = builder.build();
    let placement = placed(&view);
    let position = |slot| {
        let rest = placement.get(slot).expect("every card has a place");
        rest.pose.position
    };
    assert!(
        (position(castable).y - position(in_hand).y).abs()
            < (position(castable).y - position(host).y).abs(),
        "the castable card is in the hand's row, not its permanent's"
    );
    assert!(
        position(castable).x > position(in_hand).x,
        "it lies at the right end of the hand"
    );
    assert!(
        position(held).x < position(host).x,
        "a card that can't be cast stays under the permanent"
    );
}

#[test]
fn a_card_whose_permanent_left_is_in_its_pile_again() {
    let mut builder = ViewBuilder::sample();
    let host = {
        let card = builder.card(ZoneName::Graveyard, Side::YOU, "Fiend Hunter");
        card.types = vec![CardType::Creature];
        card.slot
    };
    let held = {
        let card = builder.card(ZoneName::Exile, Side::OPPONENT, "Geist of the Moors");
        card.exiled_by = Some(host);
        card.slot
    };
    let view = builder.build();
    let placement = placed(&view);
    assert_eq!(
        placement.get(held).map(|rest| rest.place),
        Some(Place::Card {
            zone: ZoneName::Exile,
            side: Side::OPPONENT,
            row: None,
        })
    );
}

#[test]
fn a_lands_row_stands_from_its_left_end() {
    let lands = |count: usize| {
        let mut builder = ViewBuilder::new();
        let slots: Vec<ObjectId> = (0..count)
            .map(|_| {
                let card = builder.card(ZoneName::Battlefield, Side::YOU, "Wasteland");
                card.types = vec![CardType::Land];
                card.slot
            })
            .collect();
        let view = builder.build();
        let placement = placed(&view);
        slots
            .iter()
            .map(|&slot| placement.get(slot).expect("placed").pose.position.x)
            .collect::<Vec<f32>>()
    };
    // A land that leaves from the row's right end moves none of the others.
    let (two, one) = (lands(2), lands(1));
    assert!((two[0] - one[0]).abs() < 1e-3, "{two:?} {one:?}");
}

#[test]
fn an_artifact_with_a_mana_ability_stands_among_the_lands_after_them() {
    let mut builder = ViewBuilder::sample();
    let mut permanent = |name: &str, types: Vec<CardType>, mana_ability: bool| {
        let card = builder.card(ZoneName::Battlefield, Side::OPPONENT, name);
        card.types = types;
        card.mana_ability = mana_ability;
        card.slot
    };
    let rock = permanent("Mana Crypt", vec![CardType::Artifact], true);
    // A land stands before the rock, as on the web, though it entered after.
    let land = permanent("Island", vec![CardType::Land], true);
    let equipment = permanent("Leonin Scimitar", vec![CardType::Artifact], false);
    // A creature stands with the creatures, whatever it taps for.
    let dork = permanent(
        "Steel Overseer",
        vec![CardType::Artifact, CardType::Creature],
        true,
    );
    let view = builder.build();
    let placement = placed(&view);
    let row = |slot| match placement.get(slot).expect("every card has a place").place {
        Place::Card { row, .. } => row,
        place @ (Place::Layer | Place::Revealed | Place::SharedPile(_)) => {
            panic!("a permanent rests in a row, not {place:?}")
        }
    };
    assert_eq!(row(rock), Some(RowName::Lands));
    assert_eq!(row(land), Some(RowName::Lands));
    let x = |slot| placement.get(slot).expect("placed").pose.position.x;
    assert!(x(land) < x(rock), "the land stands left of the rock");
    assert_eq!(row(equipment), Some(RowName::Others));
    assert_eq!(row(dork), Some(RowName::Creatures));
}

#[test]
fn game_locations_round_trip_across_the_frame_boundary() {
    use kit_frame::frame::Place as FramePlace;

    for zone in [
        ZoneName::Library,
        ZoneName::Hand,
        ZoneName::Battlefield,
        ZoneName::Graveyard,
        ZoneName::Exile,
        ZoneName::Stack,
        ZoneName::Nowhere,
        ZoneName::Sideboard,
        ZoneName::Merged,
        ZoneName::Command,
        ZoneName::Ante,
    ] {
        for side in [Side::YOU, Side::OPPONENT] {
            for row in [
                None,
                Some(RowName::Creatures),
                Some(RowName::Others),
                Some(RowName::Lands),
            ] {
                let place = Place::Card { zone, side, row };
                assert_eq!(Place::in_frame(place.into()), Some(place));
            }
        }
    }
    assert_eq!(Place::in_frame(Place::Layer.into()), Some(Place::Layer));
    assert_eq!(
        Place::in_frame(Place::Revealed.into()),
        Some(Place::Revealed)
    );
    assert_eq!(FramePlace::from(Place::Revealed).label(), "revealed");
}

#[test]
fn stack_locations_group_under_one_label_but_keep_their_sides() {
    use kit_frame::frame::Place as FramePlace;

    let on_stack = |side| {
        FramePlace::from(Place::Card {
            zone: ZoneName::Stack,
            side,
            row: None,
        })
    };
    let yours = on_stack(Side::YOU);
    let theirs = on_stack(Side::OPPONENT);
    assert_eq!(yours.label(), "stack");
    assert_eq!(theirs.label(), "stack");
    assert_ne!(yours, theirs);
}
