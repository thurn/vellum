// Generated from the card store by `just card header`: notes go below the end marker.
//! Nomad Stadium
//! Land
//!
//! {T}: Add {W}. This land deals 1 damage to you.
//! Threshold — {W}, {T}, Sacrifice this land: You gain 4 life. Activate only if there are seven or
//! more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 1d7e4e01ce1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NomadStadium
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::White)),
                deal_damage_to(you(), 1),
            ]),
        ),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&gain_life(you(), 4)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
