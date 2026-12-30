// Generated from the card store by `just card header`: notes go below the end marker.
//! Yawgmoth's Bargain {4}{B}{B}
//! Enchantment
//!
//! Skip your draw step.
//! Pay 1 life: Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YawgmothsBargain
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Life(1)])).effect(&draw(you(), 1)),
    ])
    .card();
