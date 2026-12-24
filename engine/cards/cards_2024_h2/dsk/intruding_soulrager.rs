// Generated from the card store by `just card header`: notes go below the end marker.
//! Intruding Soulrager {U}{R}
//! Creature — Spirit, 2/2
//!
//! Vigilance
//! {T}, Sacrifice a Room: This creature deals 2 damage to each opponent. Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrudingSoulrager
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Subtype(Subtype::Room)),
    ]))
    .effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        },
        draw(you(), 1),
    ]))])
    .card();
