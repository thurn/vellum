// Generated from the card store by `just card header`: notes go below the end marker.
//! Canopy Stalker {3}{G}
//! Creature — Cat, 4/2
//!
//! This creature must be blocked if able.
//! When this creature dies, you gain 1 life for each creature that died this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanopyStalker
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
        }),
    ])
    .card();
