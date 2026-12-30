//! "A name originally printed in the [expansion] expansion" (`Filter::NameFirstPrintedIn`), with
//! test-only cards and a hand-made expansion: the question is about the name a permanent has now
//! (CR 201.2).

use vellum_card::definition::SetCode;
use vellum_card::effect::build::{create_copy, destroy_without_regeneration, permanents, target};
use vellum_card::prelude::{Ability, CardDef, Face, Filter, TargetSpec, Types, card, you};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::FaceIx;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Memo, Zone};
use crate::facade::{CardTable, Decklist, Profile};

const TESTLAND: &SetCode = &SetCode {
    code: "tst",
    name: "Testland",
    names: &["Test Native"],
};

const CREATURE: &[Face] = &[Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::CREATURE)
    .power_toughness(1, 1)];

const fn creature(name: &'static str) -> CardDef {
    card(name, CREATURE)
}

static NATIVE: CardDef = creature("Test Native");
static STRANGER: CardDef = creature("Test Stranger");

/// "Destroy all nontoken permanents with a name originally printed in the Testland expansion.
/// They can't be regenerated."
static CHIME: CardDef = card(
    "Test Chime",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::All(&[
                Filter::Not(&Filter::Token),
                Filter::NameFirstPrintedIn(TESTLAND),
            ])))),
        ])],
);

/// The same without "nontoken".
static SWEEP: CardDef = card(
    "Test Sweep",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&destroy_without_regeneration(permanents(
                Filter::NameFirstPrintedIn(TESTLAND),
            ))),
        ])],
);

/// "Create a token that's a copy of target creature."
static TWIN: CardDef = card(
    "Test Twin",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&create_copy(you(), target()))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &NATIVE, &STRANGER, &CHIME, &SWEEP, &TWIN]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Native"),
    (2, "Test Stranger"),
    (2, "Test Chime"),
    (2, "Test Sweep"),
    (2, "Test Twin"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn play(g: &mut Game, spell: &str) {
    let me = g.me;
    let slot = g.give(me, spell, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
}

/// How many permanents are of the card `name`, tokens that copy it included.
fn count(g: &Game, name: &str) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == name)
        .count()
}

/// The card `name` on `player`'s battlefield face down.
fn face_down(g: &mut Game, player: Seat, name: &str) -> Slot {
    let slot = g.give(player, name, Zone::Battlefield);
    g.s.board().set_face(slot, FaceIx::DOWN);
    g.s.board().remember(slot, Memo::Morphed).unwrap();
    slot
}

#[test]
fn permanents_with_a_listed_name_are_destroyed_whoever_controls_them() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Native", Zone::Battlefield);
    g.give(them, "Test Native", Zone::Battlefield);
    g.give(them, "Test Stranger", Zone::Battlefield);
    play(&mut g, "Test Chime");
    assert_eq!(count(&g, "Test Native"), 0);
    assert_eq!(count(&g, "Test Stranger"), 1);
}

#[test]
fn a_token_copy_has_the_name_and_nontoken_spares_it() {
    let mut g = game();
    let me = g.me;
    g.give(me, "Test Native", Zone::Battlefield);
    play(&mut g, "Test Twin");
    assert_eq!(count(&g, "Test Native"), 2);
    play(&mut g, "Test Chime");
    assert_eq!(count(&g, "Test Native"), 1, "the token");
    play(&mut g, "Test Sweep");
    assert_eq!(count(&g, "Test Native"), 0);
}

#[test]
fn a_face_down_permanent_has_no_name() {
    let mut g = game();
    let me = g.me;
    let hidden = face_down(&mut g, me, "Test Native");
    play(&mut g, "Test Chime");
    assert_eq!(g.s.object(hidden).zone(), Zone::Battlefield);
}
