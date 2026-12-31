//! The form that a creature chooses "as this creature ... is turned face up", when Illusionary
//! Mask's replacement effect turns it up as it attacks, assigns or is dealt combat damage, or is
//! dealt damage by a spell.
//!
//! Implements: none. Exercises CR 708.11, CR 614.1a and CR 707.2.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::FaceIx;
use crate::facade::ids::Slot;
use crate::facade::state::{Memo, TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

/// "As this creature is turned face up, it becomes your choice of 5/1 or 1/5." Its morph makes the
/// game one with face-down creatures, as Illusionary Mask would.
static SHIFTER: CardDef = card(
    "Test Masked Shifter",
    &[Face::EMPTY
        .cost(mana("{4}"))
        .types(Types::CREATURE)
        .power_toughness(0, 0)
        .excepts(&[
            CopyException(&[CopyChange::PowerToughness(5, 1)]),
            CopyException(&[CopyChange::PowerToughness(1, 5)]),
        ])
        .abilities(&[Ability::replacing(&Replacement::turned_face_up_as_form(&[
            ExceptIx::new(0),
            ExceptIx::new(1),
        ]))])
        .casting(&[CastingOption::Morph(Cost::mana(mana("{4}")))])],
);

static BRUTE: CardDef = card(
    "Test Brute",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(3, 3)],
);

static FENCER: CardDef = card(
    "Test Fencer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .keywords(Keywords::FIRST_STRIKE)],
);

/// "Test Spark deals 3 damage to any target."
static SPARK: CardDef = card(
    "Test Spark",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SHIFTER, &BRUTE, &FENCER, &SPARK]);

fn game() -> Game {
    let deck = &[
        (30, LAND.name),
        (4, SHIFTER.name),
        (4, BRUTE.name),
        (2, FENCER.name),
        (2, SPARK.name),
    ];
    Game::with(&CARDS, deck, Profile::EXACT)
}

/// The shifter face down on the first player's battlefield, as Illusionary Mask's spell leaves it.
fn masked(g: &mut Game) -> Slot {
    let slot = g.give(g.me, SHIFTER.name, Zone::Battlefield);
    g.s.board().set_face(slot, FaceIx::DOWN);
    g.s.board().remember(slot, Memo::Morphed).unwrap();
    g.s.board().remember(slot, Memo::TurnsUpWhenUsed).unwrap();
    g.s.forget(g.them, slot);
    slot
}

/// Attacks with `attacker` on its owner's turn and blocks it with `blockers`, until a
/// decision comes that is no part of the declarations.
fn fight(g: &mut Game, attacker: Slot, blockers: &[Slot]) {
    let active = g.s.object(attacker).owner().expect("an owner");
    g.at(active, TurnStep::BeginningOfCombat);
    let mut left = blockers.iter();
    for _ in 0..40 {
        let d = g.decide();
        match d.kind {
            DecisionKind::Priority if g.s.turn().step() == TurnStep::EndOfCombat => return,
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker if g.s.object(attacker).is_attacking() => g.pick(Opt::Done),
            DecisionKind::Attacker => g.pick(Opt::attack(attacker)),
            DecisionKind::AttackTarget => g.pick(Opt::Defender(None)),
            DecisionKind::Blocker => match left.next() {
                Some(&blocker) => g.pick(Opt::Block(blocker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => g.pick_object(attacker),
            _ => return,
        }
    }
    panic!("the combat never asked nor ended");
}

/// Answers the open question, which `slot`'s owner must be asked, with the form `n`.
fn choose_form(g: &mut Game, slot: Slot, n: u8) {
    let d = g.decide();
    assert_eq!(
        (d.kind, Some(d.player)),
        (DecisionKind::Mode, g.s.object(slot).owner()),
        "{d:?}"
    );
    assert_eq!(d.len(), 2, "{d:?}");
    g.choose(Choice(n.into()));
}

fn size(g: &mut Game, slot: Slot) -> (i32, i32) {
    // Brings the layers up to date.
    g.current();
    (
        g.s.power(&g.t, slot).into(),
        g.s.toughness(&g.t, slot).into(),
    )
}

#[test]
fn a_masked_creature_chooses_its_form_as_it_attacks() {
    for (form, expected) in [(0, (5, 1)), (1, (1, 5))] {
        let mut g = game();
        let shifter = masked(&mut g);
        fight(&mut g, shifter, &[]);
        assert_eq!(g.s.turn().step(), TurnStep::DeclareAttackers);
        choose_form(&mut g, shifter, form);
        assert!(!g.s.object(shifter).face().is_face_down());
        assert!(g.s.object(shifter).is_attacking() && g.s.object(shifter).is_tapped());
        assert_eq!(size(&mut g, shifter), expected);
        g.s.check_invariants(&g.t).unwrap();
    }
}

/// Blocking does not turn it up: it would then assign combat damage.
#[test]
fn a_masked_blocker_chooses_its_form_as_it_assigns_damage() {
    for form in [0, 1] {
        let mut g = game();
        let shifter = masked(&mut g);
        let brute = g.give(g.them, BRUTE.name, Zone::Battlefield);
        fight(&mut g, brute, &[shifter]);
        assert_eq!(g.s.turn().step(), TurnStep::CombatDamage);
        choose_form(&mut g, shifter, form);
        g.decide();
        // As a 5/1 it kills the 3/3 and dies. As a 1/5 both survive.
        let expected = if form == 0 {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(g.s.object(brute).zone(), expected);
        assert_eq!(g.s.object(shifter).zone(), expected);
    }
}

/// A first striker deals its damage before the masked creature assigns any.
#[test]
fn a_masked_creature_chooses_its_form_as_it_is_dealt_combat_damage() {
    let mut g = game();
    let shifter = masked(&mut g);
    let fencer = g.give(g.them, FENCER.name, Zone::Battlefield);
    fight(&mut g, fencer, &[shifter]);
    assert_eq!(g.s.turn().step(), TurnStep::FirstStrikeDamage);
    choose_form(&mut g, shifter, 1);
    g.decide();
    assert_eq!(g.s.object(shifter).zone(), Zone::Battlefield);
    assert_eq!(size(&mut g, shifter), (1, 5));
}

/// The damage is dealt as the attacker's controller answers how it is divided.
#[test]
fn a_masked_creature_chooses_its_form_once_an_attacker_divided_its_damage() {
    let mut g = game();
    let shifter = masked(&mut g);
    let brute = g.give(g.me, BRUTE.name, Zone::Battlefield);
    let fencer = g.give(g.them, FENCER.name, Zone::Battlefield);
    fight(&mut g, fencer, &[shifter, brute]);
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::DamageDivision, "{d:?}");
    assert!(index_of(&d, Opt::Lethal(shifter)).is_some(), "{d:?}");
    g.pick(Opt::Lethal(shifter));
    if g.decide().kind == DecisionKind::DamageDivision {
        g.pick(Opt::Done);
    }
    choose_form(&mut g, shifter, 1);
    g.decide();
    assert_eq!(g.s.object(shifter).zone(), Zone::Battlefield);
    assert_eq!(size(&mut g, shifter), (1, 5));
}

#[test]
fn a_masked_creature_chooses_its_form_as_a_spell_deals_it_damage() {
    let mut g = game();
    let shifter = masked(&mut g);
    let spark = g.give(g.them, SPARK.name, Zone::Hand);
    g.main(g.them);
    g.pick(cast(spark));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target, "{d:?}");
    if index_of(&d, Opt::Object(shifter)).is_some() {
        g.pick(Opt::Object(shifter));
    } else {
        g.pick_object(shifter);
    }
    g.pass_both();
    choose_form(&mut g, shifter, 1);
    g.decide();
    assert_eq!(g.s.object(shifter).zone(), Zone::Battlefield);
    assert_eq!(size(&mut g, shifter), (1, 5));
}
