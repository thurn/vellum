// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyred Rusalka {W}
//! Creature — Spirit, 1/1
//!
//! {W}, Sacrifice a creature: Target creature can't attack this turn.
// End of the generated card header.
// Provisional (unread db8ebfb10943, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyredRusalka
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::creature())
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: target(),
                unless_defender_controls: None,
            },
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();
