// Generated from the card store by `just card header`: notes go below the end marker.
//! Rot Farm Skeleton {2}{B}{G}
//! Creature — Plant Skeleton, 4/1
//!
//! This creature can't block.
//! {2}{B}{G}, Mill four cards: Return this card from your graveyard to the battlefield. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (unread b8622b465bc6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RotFarmSkeleton
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{2}{B}{G}"), &[CostPart::Mill(4)]))
            .as_a_sorcery()
            .in_graveyard()
            .effect(&return_to_battlefield(this())),
    ])
    .card();
