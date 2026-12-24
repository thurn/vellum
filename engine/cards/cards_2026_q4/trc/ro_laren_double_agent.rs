// Generated from the card store by `just card header`: notes go below the end marker.
//! Ro Laren, Double Agent {2}{R}
//! Legendary Creature — Bajoran Rogue Officer, 3/2
//!
//! Seek out — Whenever you draw your second card each turn, Ro Laren deals 2 damage to each
//! opponent.
//! {1}, {T}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread de53fa170867, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoLarenDoubleAgent
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Seek out")])
    .card();
