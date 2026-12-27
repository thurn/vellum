//! "Prevent the next N damage that would be dealt to you and/or permanents you control this turn. If
//! damage is prevented this way, this deals that much damage to any target"
//! ([`prevent_next_amount_to_yours_then`]), with test-only cards: one shield that damage to any of
//! them uses up (see CR 615.7), and what its spell deals with it (see CR 615.5).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
static DEFLECTION: CardDef = card(
    "Test Deflection",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_amount_to_yours_then(&Amount::Fixed(3), 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage_to_target()),
    ])],
);
static BOLT: CardDef = card(
    "Test Bolt",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &DEFLECTION, &BOLT]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (3, BEAR.name),
    (1, DEFLECTION.name),
    (4, BOLT.name),
];

fn casts(g: &mut Game, name: &str, at: Opt) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(at);
    g.pass_both();
}

fn state(g: &mut Game, creature: Slot) -> (i64, i64, u64) {
    g.current();
    let life = |p| i64::from(g.s.player(p).life());
    (
        life(g.me),
        life(g.them),
        g.s.object(creature).damage().into(),
    )
}

#[test]
fn you_and_your_permanents_share_one_shield() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (Opt::Player(g.me), Opt::Player(g.them));
    casts(&mut g, DEFLECTION.name, them);
    // The shield covers a creature that came after it (see CR 611.2c).
    let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    casts(&mut g, BOLT.name, Opt::Object(theirs));
    assert_eq!(state(&mut g, theirs), (20, 20, 2), "not yours");
    casts(&mut g, BOLT.name, Opt::Object(mine));
    assert_eq!(state(&mut g, mine), (20, 18, 0));
    casts(&mut g, BOLT.name, me);
    assert_eq!(state(&mut g, mine), (19, 17, 0), "1 of the 3 was left");
    casts(&mut g, BOLT.name, me);
    assert_eq!(state(&mut g, mine), (17, 17, 0), "none is left");
}

#[test]
fn a_target_that_has_left_is_dealt_nothing_and_the_damage_is_prevented() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = Opt::Player(g.me);
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    casts(&mut g, DEFLECTION.name, Opt::Object(theirs));
    casts(&mut g, BOLT.name, me);
    assert_eq!(state(&mut g, theirs), (20, 20, 2));
    g.s.board().place(theirs, Zone::Graveyard).unwrap();
    casts(&mut g, BOLT.name, me);
    let life = |p| i64::from(g.s.player(p).life());
    assert_eq!((life(g.me), life(g.them)), (19, 20));
}
