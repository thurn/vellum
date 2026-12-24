// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Spider {3}{G}{G}
//! Creature — Spider, 3/5
//!
//! Reach (This creature can block creatures with flying.)
//! Sacrifice a land: This creature deals 1 damage to each creature with flying.
// End of the generated card header.
// Provisional (unread c88addb2991b, rulings, ui): `just set debt` says what is left to settle.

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
