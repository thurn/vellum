//! Name stickers: where their words go, and the name of a stickered object as its other names, its
//! face and its zone change ([CR 123.6](https://yawgatog.com/resources/magic-rules/#R1236)).

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    may_put_sticker_of, modify, nonland_permanent_you_own, target, transform, turn_face_down,
};
use vellum_card::{ObjectAbility, SheetId, StickerId, StickerKind, card, card_with_shape};
use vellum_kernel::relayout::Relayout as _;

use super::LAND;
use super::cast::Game;
use crate::facade::card::{
    Ability, CardDef, Cost, Duration, Face, FaceIx, LayerSpec, Modification, Objects, Purpose,
    Subtype, Subtypes, TargetKind, TargetSpec, Types,
};
use crate::facade::filter::{Filter, same_name};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Large, Opt, Profile};

static CREATURE: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE));

const NAME: u8 = 0;
const RENAME: u8 = 1;
const TRANSFORM: u8 = 2;
const FACE_DOWN: u8 = 3;

/// "{0}: You may put a name sticker on a nonland permanent you own", "Target creature is named Humble
/// Merchant until end of turn", "Transform target creature" and "Turn target creature face down".
static DEVICE: CardDef = card(
    "Test Label Maker",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&may_put_sticker_of(
                StickerKind::Name,
                nonland_permanent_you_own(),
            )),
            Ability::activated(Cost::NONE)
                .target(&CREATURE)
                .effect(&modify(
                    target(),
                    &[Modification::SetName("Humble Merchant")],
                    Duration::EndOfTurn,
                )),
            Ability::activated(Cost::NONE)
                .target(&CREATURE)
                .effect(&transform(target())),
            Ability::activated(Cost::NONE)
                .target(&CREATURE)
                .effect(&turn_face_down(target())),
        ],
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);

static WOLF: CardDef = card_with_shape(
    "Test Wolf of Four Words",
    Shape::Transforming,
    &[
        Face::EMPTY
            .named("Test Wolf of Four Words")
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .for_shape(Shape::Transforming, FaceIx::FRONT),
        Face::EMPTY
            .named("Howler")
            .types(Types::CREATURE)
            .power_toughness(3, 3)
            .for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

/// "Equipped creature has all names of nonlegendary creature cards in addition to its name."
static KIT: CardDef = card(
    "Test Spy Gear",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AllNames(&Filter::Types(Types::CREATURE))],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &DEVICE, &BEAR, &WOLF, &KIT]);
const DECK: &Decklist = &[
    (42, LAND.name),
    (1, KIT.name),
    (1, DEVICE.name),
    (8, BEAR.name),
    (8, WOLF.name),
];

/// Its names are Eldrazi, Guacamole and Tightrope.
const SHEET: SheetId = SheetId::new(1);
const ELDRAZI: u8 = 0;
const GUACAMOLE: u8 = 1;

fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.t.register_sheets(me, &[SHEET]);
    g.s.give_sheet(me, SHEET).unwrap();
    let device = g.give(me, DEVICE.name, Zone::Battlefield);
    (g, device)
}

fn activate(g: &mut Game, device: Slot, index: u8) {
    g.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    });
}

/// Aims the device's ability `index` at `target`, the only creature.
fn aim(g: &mut Game, device: Slot, index: u8, target: Slot) {
    activate(g, device, index);
    if g.current().prompt.purpose != Purpose::NamePosition
        && g.current().kind == crate::facade::DecisionKind::Target
    {
        g.pick_object(target);
    }
    g.pass_both();
}

/// Starts to put the name sticker in `sticker` on `on`, up to the question of where it goes.
fn start(g: &mut Game, device: Slot, on: Slot, sticker: u8) {
    activate(g, device, NAME);
    g.pass_both();
    g.pick(Opt::Object(on));
    let id = StickerId {
        sheet: 0,
        slot: sticker,
    };
    g.pick(Opt::Number(Purpose::sticker_option(id)));
}

/// Puts it after the first `after` words.
fn place(g: &mut Game, device: Slot, on: Slot, sticker: u8, after: u8) {
    start(g, device, on, sticker);
    g.pick(Opt::Number(after));
}

fn name(g: &Game, slot: Slot) -> Vec<&'static str> {
    g.s.names_of(&g.t, slot).own().collect()
}

/// CR 123.6b: "that object’s controller chooses a position in that object’s name", though its owner
/// puts the sticker on it.
#[test]
fn the_controller_of_the_object_chooses_the_place() {
    let (mut g, device) = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let other = g.give(me, BEAR.name, Zone::Battlefield);
    g.s.board().set_controller(bear, them);
    start(&mut g, device, bear, ELDRAZI);
    let d = g.current();
    assert_eq!((d.player, d.prompt.purpose), (them, Purpose::NamePosition));
    assert_eq!(d.candidates.options().count(), 3);
    g.pick(Opt::Number(1));
    assert_eq!(name(&g, bear), ["Test Eldrazi Bear"]);
    // What the question's options said, by the number of words before the new one.
    assert_eq!(
        g.s.names_with_new_sticker(&g.t, g.s.object_ref(bear)),
        [
            "Eldrazi Test Bear",
            "Test Eldrazi Bear",
            "Test Bear Eldrazi"
        ]
    );
    assert_eq!(g.s.permanent_name(&g.t, bear), "Test Eldrazi Bear");
    assert!(g.s.has_name(&g.t, bear, "Test Eldrazi Bear"));
    assert!(!g.s.has_name(&g.t, bear, BEAR.name));
    let [one, two] = [bear, other].map(|slot| g.s.names_of(&g.t, slot));
    assert!(!same_name(one, two));
}

/// CR 123.6c: "The position and timestamp order of each name sticker on an object is remembered as
/// the object that sticker is on moves from one public zone to another".
#[test]
fn places_last_through_public_zones() {
    let (mut g, device) = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    place(&mut g, device, bear, ELDRAZI, 1);
    place(&mut g, device, bear, GUACAMOLE, 2);
    let both = ["Test Eldrazi Guacamole Bear"];
    assert_eq!(name(&g, bear), both);
    for zone in [Zone::Graveyard, Zone::Exile, Zone::Battlefield] {
        (g.s.move_object(&mut Sink::off(), bear, zone, Place::Top)).unwrap();
        assert_eq!(name(&g, bear), both, "{zone:?}");
    }
    let large = g.s.try_relayout::<vellum_kernel::Large>(&g.t).unwrap();
    let back = large.try_relayout::<vellum_kernel::Small>(&g.t).unwrap();
    assert_eq!(
        name(&g, bear),
        back.names_of(&g.t, bear).own().collect::<Vec<_>>()
    );
    (g.s.move_object(&mut Sink::off(), bear, Zone::Hand, Place::Top)).unwrap();
    assert_eq!(name(&g, bear), [BEAR.name]);
}

/// CR 123.6c: name stickers apply "in timestamp order" with an effect that sets the name, which
/// takes the words of the earlier one away (see CR 612.8).
#[test]
fn a_name_set_later_replaces_the_earlier_words_only() {
    let (mut g, device) = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    place(&mut g, device, bear, ELDRAZI, 2);
    assert_eq!(name(&g, bear), ["Test Bear Eldrazi"]);
    aim(&mut g, device, RENAME, bear);
    assert_eq!(name(&g, bear), ["Humble Merchant"]);
    place(&mut g, device, bear, GUACAMOLE, 1);
    assert_eq!(name(&g, bear), ["Humble Guacamole Merchant"]);
    // Off the battlefield only the stickers are left, in the places they were given.
    (g.s.move_object(&mut Sink::off(), bear, Zone::Graveyard, Place::Top)).unwrap();
    assert_eq!(name(&g, bear), ["Test Guacamole Bear Eldrazi"]);
}

/// CR 123.6c: "If there are fewer words in the object’s current name, the word on that sticker is
/// added at the end of its name instead." The place counts again once the words are back.
#[test]
fn a_place_past_the_words_of_the_other_face_is_the_end() {
    let (mut g, device) = game();
    let wolf = g.give(g.me, WOLF.name, Zone::Battlefield);
    place(&mut g, device, wolf, ELDRAZI, 4);
    assert_eq!(name(&g, wolf), ["Test Wolf of Four Eldrazi Words"]);
    aim(&mut g, device, TRANSFORM, wolf);
    assert_eq!(name(&g, wolf), ["Howler Eldrazi"]);
    aim(&mut g, device, TRANSFORM, wolf);
    assert_eq!(name(&g, wolf), ["Test Wolf of Four Eldrazi Words"]);
}

/// CR 123.6b: "If that object has no name, its name becomes the word added by the name sticker."
/// There is one place for it, so nothing is asked.
#[test]
fn a_nameless_creature_is_named_by_its_sticker() {
    let (mut g, device) = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    aim(&mut g, device, FACE_DOWN, bear);
    assert_eq!(name(&g, bear), [""; 0]);
    start(&mut g, device, bear, ELDRAZI);
    assert_ne!(g.current().prompt.purpose, Purpose::NamePosition);
    assert_eq!(name(&g, bear), ["Eldrazi"]);
}

/// CR 608.2h: a permanent that has left is compared "using its last known information", which holds
/// the words of its name stickers. Only the `Large` layout keeps them, so a `Small` game goes on there.
#[test]
fn a_departed_permanent_keeps_its_stickered_name() {
    let (mut g, device) = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    place(&mut g, device, bear, ELDRAZI, 0);
    let object = g.s.object_ref(bear);
    let permanent = g.s.permanent_at(bear).unwrap();
    assert!(g.s.record_last_known(&g.t, permanent).is_err());
    let mut large = g.s.try_relayout::<Large>(&g.t).unwrap();
    let (object, bear) = (object.relayout::<Large>(), bear.into());
    let permanent = large.permanent_at(bear).unwrap();
    large.record_last_known(&g.t, permanent).unwrap();
    (large.move_object(&mut Sink::off(), bear, Zone::Hand, Place::Top)).unwrap();
    let names = large.last_known(object).unwrap().names(&g.t);
    assert!(names.include("Eldrazi Test Bear"));
    assert!(!names.include(BEAR.name));
    assert!(large.try_relayout::<vellum_kernel::Small>(&g.t).is_err());
}

/// CR 123.5: a stickered card keeps its stickers as it is cast from a public zone, so the spell has
/// the changed name, both as it is proposed and among the names cast this turn.
#[test]
fn a_stickered_card_is_cast_under_its_changed_name() {
    let (mut g, device) = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    place(&mut g, device, bear, ELDRAZI, 0);
    (g.s.move_object(&mut Sink::off(), bear, Zone::Graveyard, Place::Top)).unwrap();
    let face = &BEAR.faces[0];
    assert!(g.s.has_name_as_spell(&g.t, bear, face, "Eldrazi Test Bear"));
    assert!(!g.s.has_name_as_spell(&g.t, bear, face, BEAR.name));
    let mut large = g.s.try_relayout::<Large>(&g.t).unwrap();
    let me = g.me;
    large.note_spell_names(&g.t, me, bear.into()).unwrap();
    assert!(large.shares_name_with_cast(&g.t, [Some("Eldrazi Test Bear"), None].into()));
    assert!(!large.shares_name_with_cast(&g.t, [Some(BEAR.name), None].into()));
}

/// CR 123.6c and CR 612.7: a sticker later than the effect that gives all names adds its word to
/// each of them.
#[test]
fn a_later_sticker_adds_its_word_to_all_names() {
    let (mut g, device) = game();
    let me = g.me;
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let kit = g.give(me, KIT.name, Zone::Battlefield);
    g.s.board().attach(kit, bear);
    let wolf = |g: &Game, name: &str| g.s.has_name(&g.t, bear, name);
    assert!(wolf(&g, WOLF.name));
    place(&mut g, device, bear, ELDRAZI, 0);
    assert!(wolf(&g, "Eldrazi Test Wolf of Four Words"));
    assert!(wolf(&g, "Eldrazi Howler"));
    assert!(!wolf(&g, WOLF.name));
    assert!(!wolf(&g, "Eldrazi Test Spy Gear"));
    let other = g.give(me, WOLF.name, Zone::Battlefield);
    let share = |g: &Game| same_name(g.s.names_of(&g.t, bear), g.s.names_of(&g.t, other));
    assert!(!share(&g));
    place(&mut g, device, other, GUACAMOLE, 0);
    // No card's name has both words, and the wolf's own name is not among the bear's.
    assert!(!share(&g));
    assert!(!wolf(&g, "Guacamole Test Wolf of Four Words"));
}
