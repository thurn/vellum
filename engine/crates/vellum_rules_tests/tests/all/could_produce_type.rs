//! "Whenever a land an opponent controls is tapped for mana, tap all lands that player controls that
//! could produce any type of mana that land could produce" ([`SharedQuality::ManaCouldProduce`], see
//! CR 106.7).

use vellum_card::prelude::*;
use vellum_card::{Cost, CostPart, ManaColor, ManaSet, SharedQuality, Subject, Trigger};

use super::LAND;
use super::cast::Game;
use super::events::resolve_all;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Opt, PlayerSet, Profile};

static SAME_TYPE: &[SharedQuality] = &[SharedQuality::ManaCouldProduce];

static WEB: CardDef = card(
    "Test Web",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
            Subject::A(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::EachOpponent),
            ])),
            Players::EachPlayer,
        ))
        .effect(&Effect::Tap(permanents_controlled_by(
            &Players::ThatPlayer,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::SharesOneOf(&SAME_TYPE, &Objects::TriggeredOn),
            ]),
        )))])],
);
/// "{T}: Add {C}" and "{T}, Sacrifice this land: Add {G}."
static VEIN: CardDef = card(
    "Test Vein",
    &[Face::EMPTY.types(Types::LAND).abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(ManaCost::NONE, &[CostPart::TAP, CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Green),
        ),
    ])],
);
static COLORLESS: CardDef = card(
    "Test Colorless Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);
static GREEN: CardDef = card(
    "Test Green Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);
static RED: CardDef = card(
    "Test Red Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])],
);

static ORB: CardDef = card(
    "Test Orb",
    &[Face::EMPTY
        .cost(ManaCost::generic(0))
        .types(Types::ARTIFACT)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WEB, &VEIN, &COLORLESS, &GREEN, &RED, &ORB]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (4, WEB.name),
    (4, VEIN.name),
    (4, COLORLESS.name),
    (4, GREEN.name),
    (4, RED.name),
    (4, ORB.name),
];

/// Activates the mana ability of `land` at `ability` among those offered.
fn activates(g: &mut Game, land: Slot, ability: usize) {
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::only(g.me),
        ..Profile::EXACT
    });
    let d = g.decide();
    let chosen = (0..d.len())
        .map(Choice::at)
        .filter(|&c| matches!(d.candidates.option(c), Some(Opt::Mana { slot, .. } | Opt::Activate { slot, .. }) if slot == land))
        .nth(ability);
    let offered: Vec<_> = (0..d.len())
        .map(|at| d.candidates.option(Choice::at(at)))
        .collect();
    g.choose(chosen.unwrap_or_else(|| panic!("not offered: {offered:?}")));
}

/// Taps a Vein for mana by its ability at `ability` and says which of the lands beside it the Web
/// taps: a colorless one, a green one, a red one and one of the Web's controller.
fn tapped(ability: usize) -> [bool; 4] {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.them, WEB.name, Zone::Battlefield);
    // Something to do with the mana, so that its player keeps priority.
    g.give(g.me, ORB.name, Zone::Hand);
    let vein = g.give(g.me, VEIN.name, Zone::Battlefield);
    let mine = [COLORLESS.name, GREEN.name, RED.name];
    let [colorless, green, red] = mine.map(|name| g.give(g.me, name, Zone::Battlefield));
    let theirs = g.give(g.them, GREEN.name, Zone::Battlefield);
    activates(&mut g, vein, ability);
    assert_eq!(g.s.stack().len(), 1, "the Web's ability uses the stack");
    let made = g.s.player(g.me).mana().amounts();
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).mana().amounts(), made, "it makes no mana");
    [colorless, green, red, theirs].map(|slot| g.s.object(slot).is_tapped())
}

/// Every type that any ability of the land could produce counts, not the type it was tapped for
/// alone, and colorless is one of the types.
#[test]
fn lands_that_could_produce_any_type_the_land_could_are_tapped() {
    assert_eq!(tapped(0), [true, true, false, false]);
}

/// The land was sacrificed for its mana, and is read as it last was (see CR 608.2h).
#[test]
fn a_land_that_left_is_read_as_it_last_was() {
    assert_eq!(tapped(1), [true, true, false, false]);
}
