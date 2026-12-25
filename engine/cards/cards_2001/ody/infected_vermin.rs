// Generated from the card store by `just card header`: notes go below the end marker.
//! Infected Vermin {2}{B}
//! Creature — Rat, 1/1
//!
//! {2}{B}: This creature deals 1 damage to each creature and each player.
//! Threshold — {3}{B}: This creature deals 3 damage to each creature and each player. Activate only
//! if there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread f23b0adc26b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfectedVermin
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(1),
        }),
        Ability::activated(Cost::mana(mana("{3}{B}")))
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(3),
            }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
