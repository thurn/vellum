// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword Coast Serpent {5}{U}{U}
//! Creature — Serpent Dragon, 6/6
//!
//! This creature can't be blocked as long as you've cast a noncreature spell this turn.
//!
//! Capsizing Wave {1}{U}
//! Instant — Adventure
//!
//! Return target creature to its owner's hand. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Provisional (unread 69245e7bddf1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SwordCoastSerpent,
    PrintedShape::SwordCoastSerpent,
    &[
        Printed::SwordCoastSerpent.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::CastSpellThisTurn(
            Players::You,
            &Filter::Not(&Filter::Types(Types::CREATURE)),
        ))]),
        Printed::CapsizingWave.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target()))]),
    ],
);
