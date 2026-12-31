//! "Until your next upkeep, this creature can't phase out" (`Governed::CantPhaseOut`) and "when this
//! creature phases out or leaves the battlefield", shown with a test card that has both, the keyword
//! phasing, and one that phases out a target. An ability that triggers when a permanent phases out
//! looks back in time ([CR 603.10b]): "Abilities that trigger when a permanent phases out look back
//! in time."
//!
//! [CR 603.10b]: https://yawgatog.com/resources/magic-rules/#R60310b

use vellum_card::definition::card;
use vellum_card::effect::build::{gain_life, phase_out, target, you};
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, Duration, Effect, Face, Governed, Keywords, ManaCost,
    ObjectAbility, Objects, Players, RuleChange, TargetSpec, Trigger, Types, When,
};

use super::LAND;
use super::cast::{Game, object_index};
use crate::facade::bitboard::Bitboard;
use crate::facade::continuous::layers;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Entry, Reason};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::turn;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

/// A 2/2 with phasing, "When this creature phases out or leaves the battlefield, you gain 3 life"
/// and "{0}: Until your next upkeep, this creature can't phase out."
static FAMILIAR: CardDef = card(
    "Test Familiar",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        keywords: Keywords::PHASING,
        has_mana_cost: true,
        abilities: &[
            Ability::triggered(&const { Trigger::PHASES_OUT.also(&Trigger::LEAVES) })
                .effect(&const { gain_life(you(), 3) }),
            Ability::activated(Cost::mana(ManaCost::NONE)).effect(&Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::CantPhaseOut(Objects::This),
                    when: When::Never,
                },
                duration: Duration::UntilYourNextUpkeep,
            }),
        ],
        ..Face::EMPTY
    }],
);
/// "{T}: Target creature phases out."
static RIFT: CardDef = card(
    "Test Rift",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&const { phase_out(target()) })],
        ..Face::EMPTY
    }],
);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &FAMILIAR, &RIFT]);
    Game::with(
        &CARDS,
        &[(34, LAND.name), (4, FAMILIAR.name), (2, RIFT.name)],
        Profile::EXACT,
    )
}

fn settle(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    if let Err(violation) = g.s.check_invariants(&g.t) {
        panic!("{violation:?}");
    }
}

/// Ends the turn of the player who isn't `active` and begins the turn of `active`, through its
/// untap step.
fn untap_step_of(g: &mut Game, active: Seat) {
    let before = if active == g.me { g.them } else { g.me };
    g.at(before, TurnStep::End);
    settle(g);
    turn::end_step(&mut g.s, &g.t, &mut g.x.events).unwrap();
    turn::begin_turn(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.turn().active(), active);
    settle(g);
}

fn activate(g: &mut Game, slot: Slot, ability: u8, at: Option<Slot>) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(ability)),
    });
    let d = g.current();
    if let Some(at) = at
        && d.kind != DecisionKind::Priority
    {
        g.choose(object_index(&d, at).expect("a target offered"));
    }
    g.pass_both();
}

#[test]
fn phasing_out_triggers_once_whatever_phases_it_out() {
    for by_effect in [false, true] {
        let mut g = game();
        let me = g.me;
        let familiar = g.give(me, FAMILIAR.name, Zone::Battlefield);
        let other = g.give(me, FAMILIAR.name, Zone::Battlefield);
        if by_effect {
            let rift = g.give(me, RIFT.name, Zone::Battlefield);
            g.main(me);
            activate(&mut g, rift, 0, Some(familiar));
            // The other one didn't phase out, so its ability stays silent.
            assert_eq!(g.s.phased_out(), Bitboard::single(familiar));
            assert_eq!(g.s.triggers().len() + g.s.stack().len(), 1);
        } else {
            settle(&mut g);
            untap_step_of(&mut g, me);
            assert!(g.s.phased_out().contains(familiar) && g.s.phased_out().contains(other));
            assert_eq!(g.s.triggers().len(), 2);
        }
    }
}

#[test]
fn leaving_the_battlefield_triggers_the_same_ability() {
    let mut g = game();
    let me = g.me;
    let familiar = g.give(me, FAMILIAR.name, Zone::Battlefield);
    settle(&mut g);
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        Bitboard::single(familiar),
        Zone::Exile,
        Reason::Effect,
        Entry::default(),
    )
    .unwrap();
    assert_eq!(g.s.triggers().len(), 1);
}

/// The effect ends as its controller's upkeep begins, after the untap step it kept the creature
/// through, and it stops an effect as it stops the keyword.
#[test]
fn it_cant_phase_out_until_its_controllers_next_upkeep() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let familiar = g.give(me, FAMILIAR.name, Zone::Battlefield);
    let other = g.give(me, FAMILIAR.name, Zone::Battlefield);
    let rift = g.give(me, RIFT.name, Zone::Battlefield);
    g.main(me);
    activate(&mut g, familiar, 1, None);
    activate(&mut g, rift, 0, Some(familiar));
    assert!(g.s.phased_out().is_empty() && g.s.triggers().is_empty());
    untap_step_of(&mut g, them);
    untap_step_of(&mut g, me);
    assert_eq!(g.s.phased_out(), Bitboard::single(other));
    assert_eq!(g.s.triggers().len(), 1);
    while g.s.turn().step() != TurnStep::PrecombatMain {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(crate::facade::Choice(0));
        }
    }
    activate(&mut g, rift, 0, Some(familiar));
    assert!(g.s.phased_out().contains(familiar));
}
