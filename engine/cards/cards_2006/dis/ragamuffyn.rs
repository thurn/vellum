// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragamuffyn {2}{B}
//! Creature — Zombie Cleric, 2/2
//!
//! Hellbent — {T}, Sacrifice a creature or land: Draw a card. Activate only if you have no cards in
//! hand.
// End of the generated card header.
// Provisional (unread d242cf54ce13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ragamuffyn
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ])),
    ]))
    .only_if(&Condition::Compare(
        Amount::Count(&hand_of(&Players::You)),
        Comparison::Equal,
        Amount::Fixed(0),
    ))
    .effect(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Hellbent")])
    .card();
