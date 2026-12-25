// Generated from the card store by `just card header`: notes go below the end marker.
//! Brambleback Brute {2}{R}
//! Creature — Giant Warrior, 4/5
//!
//! This creature enters with two -1/-1 counters on it.
//! {1}{R}, Remove a counter from this creature: Target creature can't block this turn. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (unread 0de84d505436, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BramblebackBrute
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::remove_any()]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
