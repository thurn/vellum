//! Which half of a split card its face shows: a Room's, or one with aftermath.

use game_table::faces::FaceList;
use vellum_card_records::{TokenMakers, card_records_among};
use vellum_protocol::testing::ViewBuilder;

/// A record names a Room after one half in every zone. Only a spell on the stack, a way to cast
/// the card and an ability of a door show that half alone.
#[test]
fn a_room_shows_one_half_only_on_the_stack_and_for_its_abilities() {
    use game_table::faces::{SplitFace, SplitPrint};
    use vellum_protocol::protocol::{DoorSide, ObjectId, ObjectView, Side, ZoneName};

    let room = "Grand Entryway // Elegant Rotunda";
    let mut list = FaceList::from_records(&card_records_among([room, "Island"], TokenMakers::NONE));
    list.add_plates();
    let shows = |face| list.get(face).unwrap().split.clone();
    let whole = list.find(room).expect("the card is listed");
    assert!(matches!(
        shows(whole),
        Some(SplitFace::Whole(SplitPrint::Sideways, _))
    ));
    for (index, (half, side)) in [
        ("Grand Entryway", DoorSide::Left),
        ("Elegant Rotunda", DoorSide::Right),
    ]
    .into_iter()
    .enumerate()
    {
        let object = |zone| ObjectView::card(ObjectId(1), half, zone, Side::YOU, Side::YOU);
        for zone in [ZoneName::Hand, ZoneName::Battlefield, ZoneName::Graveyard] {
            assert_eq!(
                list.find_object(&object(zone)),
                Some(whole),
                "{half} in {zone:?}"
            );
        }
        let alone = Some(SplitFace::Half(SplitPrint::Sideways, side));
        let spell = list.find_object(&object(ZoneName::Stack)).unwrap();
        assert_eq!(shows(spell), alone);
        assert_eq!(list.get(spell).unwrap().names, [half]);
        let way = u8::try_from(index).unwrap();
        assert_eq!(list.face_of("Grand Entryway", way), Some(spell));
        let trigger = list
            .ability_face(half, None, true, 0, (None, None))
            .unwrap();
        assert_ne!(trigger, spell, "the trigger has a plate");
        assert_eq!(shows(trigger), alone);
    }
    let island = list.find("Island").unwrap();
    assert_eq!(shows(island), None);
}

/// A split card with aftermath shows the half that was cast on the stack and each half alone in
/// the chooser. In the graveyard it is the whole card, or its aftermath half alone while that is
/// all its owner may cast.
#[test]
fn an_aftermath_half_is_shown_alone_on_the_stack_and_when_only_it_may_be_cast() {
    use game_table::faces::{SplitFace, SplitPrint};
    use vellum_protocol::protocol::{DoorSide, ObjectId, ObjectView, Side, ZoneName};

    let name = "Cut // Ribbons";
    let list = FaceList::from_records(&card_records_among([name], TokenMakers::NONE));
    let whole = list.find(name).expect("the card is listed");
    let object = |half, zone| ObjectView::card(ObjectId(1), half, zone, Side::YOU, Side::YOU);
    for (index, half, side) in [(0, "Cut", DoorSide::Left), (1, "Ribbons", DoorSide::Right)] {
        let spell = list.find_object(&object(half, ZoneName::Stack)).unwrap();
        let face = list.get(spell).unwrap();
        assert_eq!(face.names, [half]);
        assert_eq!(
            face.split,
            Some(SplitFace::Half(SplitPrint::Aftermath, side))
        );
        assert_eq!(list.face_of("Cut", index), Some(spell));
    }
    assert_eq!(
        list.find_object(&object("Cut", ZoneName::Hand)),
        Some(whole)
    );
    let mut card = object("Cut", ZoneName::Graveyard);
    card.castable_from_graveyard = true;
    assert_eq!(list.find_object(&card), Some(whole));
    card.only_aftermath = true;
    assert_eq!(list.find_object(&card), list.face_of("Cut", 1));
}

/// X is announced for Ribbons in the update that also resolves it, where the card is already
/// Cut // Ribbons in exile. The spell still shows its X until it leaves the stack.
#[test]
fn an_aftermath_half_shows_an_x_announced_in_the_update_that_resolves_it() {
    use vellum_protocol::protocol::{Side, StackItem, ZoneName};
    use vellum_protocol::script::{Act, Fact, Subject};
    use vellum_protocol::testing;

    let name = "Cut // Ribbons";
    let mut list = FaceList::from_records(&card_records_among([name], TokenMakers::NONE));
    let mut builder = ViewBuilder::new();
    let slot = builder.card(ZoneName::Exile, Side::YOU, "Cut").slot;
    let mut resolved = builder.build();
    let mut spell = resolved.objects[0].clone();
    (spell.zone, spell.name) = (ZoneName::Stack, Some("Ribbons".to_owned()));
    let mut script = testing::ScriptBuilder::default();
    script.beat([Act::Set {
        fact: Fact::Item {
            subject: Subject::Object { slot },
            item: StackItem::Spell {
                slot,
                targets: Vec::new(),
                x: Some(3),
                paid: Vec::new(),
                taps_to_pay: None,
                count: 1,
            },
        },
    }]);
    resolved.script = Some(script.build());
    assert!(list.sync_view(&resolved, &game_table::words::english()));
    let face = list.get(list.find_object_with_x(&spell, Some(3)).unwrap());
    let face = face.unwrap();
    assert_eq!(
        (face.names.as_slice(), face.declared_x),
        (&["Ribbons".to_owned()][..], Some(3))
    );
}

/// A card with fuse can be cast as either half or as both, and each way shows what is cast.
#[test]
fn a_fused_spell_shows_the_whole_card() {
    use vellum_protocol::protocol::{ObjectId, ObjectView, Side, ZoneName};

    let name = "Give // Take";
    let list = FaceList::from_records(&card_records_among([name], TokenMakers::NONE));
    let spell = |name| {
        let on_stack = ObjectView::card(ObjectId(1), name, ZoneName::Stack, Side::YOU, Side::YOU);
        list.find_object(&on_stack)
    };
    for (way, cast) in [(0, "Give"), (1, "Take"), (2, name)] {
        assert_eq!(list.face_of("Give", way), spell(cast), "{cast}");
        assert_eq!(list.get(spell(cast).unwrap()).unwrap().names[0], cast);
    }
}

/// The chooser and the stack must not show the front half twice just because both halves
/// have the same scan. A card in the hand or graveyard still uses the full scan.
#[test]
fn aftermath_halves_show_their_own_cost_and_text() {
    use game_table::faces::SplitFace;
    use vellum_protocol::protocol::ZoneName;

    let card = "Cut // Ribbons";
    let list = FaceList::from_records(&card_records_among([card], TokenMakers::NONE));
    let whole = list.find(card).unwrap();
    for (index, name, cost, rules) in [
        (0, "Cut", "{1}{R}", "4 damage"),
        (1, "Ribbons", "{X}{B}{B}", "loses X life"),
    ] {
        let way = list.face_of("Cut", index).unwrap();
        assert_ne!(way, whole);
        assert_eq!(list.find_in(ZoneName::Stack, name), Some(way));
        assert_eq!(list.find_in(ZoneName::Hand, name), Some(whole));
        assert_eq!(list.find_in(ZoneName::Graveyard, name), Some(whole));
        let face = list.get(way).unwrap();
        assert!(matches!(face.split, Some(SplitFace::Half(..))));
        assert_eq!(face.names[0], name);
        assert_eq!(face.text.mana_cost.as_deref(), Some(cost));
        assert!(face.text.rules.as_deref().unwrap().contains(rules));
    }
}
