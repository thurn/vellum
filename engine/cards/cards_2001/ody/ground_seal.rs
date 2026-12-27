// Generated from the card store by `just card header`: notes go below the end marker.
//! Ground Seal {1}{G}
//! Enchantment
//!
//! When this enchantment enters, draw a card.
//! Cards in graveyards can't be the targets of spells or abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GroundSeal
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TargetGraveyardCards,
            when: When::Never,
        }),
    ])
    .card();
