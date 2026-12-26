//! "Any number of target" in a mode: the list of targets outgrows the small layout, and the game
//! goes on in the large one (see CR 700.2c).

use vellum_card::effect::build::{gain_life, return_to_hand, target, you};
use vellum_card::{
    Ability, CardDef, Face, Filter, ManaCost, Modal, Mode, TargetKind, TargetSpec, Types, card,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::layout::Large;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Outcome, Profile, Replay, Scratch, StallReason,
    apply,
};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

const BEAR_FACE: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};
/// Two creatures with names of their own, so that every target is asked for: among creatures that
/// are all alike there is nothing to ask.
static BEAR: CardDef = card("Test Bear", &[BEAR_FACE]);
static OTHER_BEAR: CardDef = card("Test Other Bear", &[BEAR_FACE]);

/// "Choose one — Return any number of target creatures to their owners' hands; or you gain 2 life."
static TIDE: CardDef = card(
    "Test Tide",
    &[Face {
        cost: ManaCost::NONE,
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::up_to(u8::MAX, TargetKind::Permanent, CREATURE)],
            ),
            Mode::new(&gain_life(you(), 2), &[]),
        ]))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &OTHER_BEAR, &TIDE]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (10, "Test Bear"),
    (10, "Test Other Bear"),
    (10, "Test Tide"),
];

/// The ninth target has no room in the small layout, so the game stops there, and in the large
/// layout the mode takes it and returns the ten creatures chosen.
#[test]
fn a_mode_with_ten_targets_continues_in_large() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..10 {
        g.give(g.them, BEAR.name, Zone::Battlefield);
        g.give(g.them, OTHER_BEAR.name, Zone::Battlefield);
    }
    let tide = g.give(g.me, TIDE.name, Zone::Hand);
    g.pick(cast(tide));
    // The first mode, and then ten targets.
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Mode);
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    g.pick(Opt::Number(10));

    for _ in 0..8 {
        assert_eq!(g.decide().kind, DecisionKind::Target);
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
    assert_eq!(g.decide().kind, DecisionKind::Target);
    let mut wide = g.s.widen();
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    assert_eq!(g.s.outcome(), Some(Outcome::Stalled(StallReason::Capacity)));

    let mut scratch = Scratch::<Large>::new();
    for _ in 0..2 {
        let d = crate::facade::engine::decision(&wide, &g.t, &mut scratch.events).unwrap();
        assert_eq!(d.kind, DecisionKind::Target);
        apply(&mut wide, &g.t, &mut scratch, &mut Replay, Choice(0));
    }
    assert_eq!(wide.stack()[0].targets.len(), 10);
    for _ in 0..2 {
        crate::facade::continuous::layers::refresh(&mut wide, &g.t, &mut scratch.events).unwrap();
        let d = crate::facade::engine::decision(&wide, &g.t, &mut scratch.events).unwrap();
        assert_eq!(d.kind, DecisionKind::Priority);
        apply(&mut wide, &g.t, &mut scratch, &mut Replay, Choice(0));
    }
    let left = (wide.battlefield().iter()).filter(|&&slot| wide.controller(slot) == g.them);
    assert_eq!(left.count(), 10);
}
