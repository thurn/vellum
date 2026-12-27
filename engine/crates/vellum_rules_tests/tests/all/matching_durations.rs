//! "Gain control of target creature for as long as that creature is enchanted."
//! (`Duration::WhileAffectedMatches`, see CR 611.2b): it begins only on a creature that is
//! enchanted, goes on while any Aura is on it, and ends for good once none is.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

static THIEF: CardDef = card(
    "Test Matriarch",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileAffectedMatches(&Filter::Enchanted { ours: false }),
            ))])],
);

/// "{0}: Gain control of target creature for as long as this artifact remains tapped."
static HOLDER: CardDef = card(
    "Test Tapped Holder",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::TAPPED),
            ))])],
);

static BEAR: CardDef = card(
    "Test Enchanted Bear",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static AURA: CardDef = card(
    "Test Plain Aura",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[Ability::spell().target(&TargetSpec::creature())])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &THIEF, &HOLDER, &BEAR, &AURA]);

const DECK: &Decklist = &[
    (30, LAND.name),
    (2, THIEF.name),
    (1, HOLDER.name),
    (2, BEAR.name),
    (3, AURA.name),
];

/// The state-based checks run, as before any player receives priority.
fn check(g: &mut Game) {
    g.current();
    while crate::facade::sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap() {}
}

/// Puts an Aura of mine onto the battlefield attached to `host`.
fn enchant(g: &mut Game, host: Slot) -> Slot {
    let aura = g.give(g.me, AURA.name, Zone::Battlefield);
    g.s.board().attach(aura, host);
    aura
}

fn moves(g: &mut Game, slot: Slot, to: Zone) {
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Bitboard::single(slot),
        to,
        Reason::Effect,
        Entry::default(),
    )
    .unwrap();
}

fn activate(g: &mut Game, thief: Slot, at: Slot) {
    g.pick(Opt::Activate {
        slot: thief,
        ability: ObjectAbility::own(0),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(at);
    }
    g.pass_both();
    check(g);
}

/// A game with my thief and their creature.
fn game() -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let thief = g.give(g.me, THIEF.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    (g, thief, bear)
}

#[test]
fn it_lasts_while_any_aura_is_on_the_creature() {
    let (mut g, thief, bear) = game();
    let (me, them) = (g.me, g.them);
    // It never begins on a creature with no Aura, even once the creature gets one.
    activate(&mut g, thief, bear);
    assert_eq!(g.s.controller(bear), them);
    let first = enchant(&mut g, bear);
    check(&mut g);
    assert_eq!(g.s.controller(bear), them);

    activate(&mut g, thief, bear);
    assert_eq!(g.s.controller(bear), me);
    // The source leaving ends nothing, and nor does one of two Auras.
    let second = enchant(&mut g, bear);
    moves(&mut g, thief, Zone::Graveyard);
    moves(&mut g, first, Zone::Graveyard);
    check(&mut g);
    assert_eq!(g.s.controller(bear), me);
    moves(&mut g, second, Zone::Graveyard);
    check(&mut g);
    assert_eq!(g.s.controller(bear), them);
    enchant(&mut g, bear);
    check(&mut g);
    assert_eq!(g.s.controller(bear), them, "it ended for good");
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}

/// The creature had no Aura for a moment, though no state-based check came then.
#[test]
fn an_aura_that_leaves_and_another_that_comes_in_one_resolution_end_it() {
    let (mut g, thief, bear) = game();
    let (me, them) = (g.me, g.them);
    let aura = enchant(&mut g, bear);
    activate(&mut g, thief, bear);
    assert_eq!(g.s.controller(bear), me);
    moves(&mut g, aura, Zone::Exile);
    enchant(&mut g, bear);
    check(&mut g);
    assert_eq!(g.s.controller(bear), them);
}

/// See CR 702.26f: an effect that tracks a permanent this way can no longer see it.
#[test]
fn a_creature_that_phases_out_goes_back() {
    let (mut g, thief, bear) = game();
    let (me, them) = (g.me, g.them);
    enchant(&mut g, bear);
    activate(&mut g, thief, bear);
    assert_eq!(g.s.controller(bear), me);
    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(bear)))
        .unwrap();
    g.s.phase_in(g.s.phasing_in_for(me)).unwrap();
    check(&mut g);
    assert_eq!(g.s.controller(bear), them);
}

/// One state-based check ends an effect bound to its source and one bound to what it is on.
#[test]
fn it_ends_beside_an_effect_whose_source_untaps() {
    let (mut g, thief, bear) = game();
    let (me, them) = (g.me, g.them);
    let other = g.give(them, BEAR.name, Zone::Battlefield);
    let holder = g.give(me, HOLDER.name, Zone::Battlefield);
    g.s.board().set_tapped(holder, true);
    let aura = enchant(&mut g, bear);
    activate(&mut g, thief, bear);
    activate(&mut g, holder, other);
    assert_eq!([bear, other].map(|slot| g.s.controller(slot)), [me, me]);
    g.s.board().set_tapped(holder, false);
    check(&mut g);
    assert_eq!([bear, other].map(|slot| g.s.controller(slot)), [me, them]);
    moves(&mut g, aura, Zone::Graveyard);
    check(&mut g);
    assert_eq!(g.s.controller(bear), them);
}
