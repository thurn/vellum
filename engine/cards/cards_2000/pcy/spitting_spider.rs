// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Spider {3}{G}{G}
//! Creature — Spider, 3/5
//!
//! Reach (This creature can block creatures with flying.)
//! Sacrifice a land: This creature deals 1 damage to each creature with flying.
// End of the generated card header.
// Phase draft c88addb2991b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingSpider
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
