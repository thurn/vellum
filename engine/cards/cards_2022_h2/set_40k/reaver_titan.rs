// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaver Titan {7}
//! Artifact — Vehicle, 10/10
//!
//! Void Shields — Protection from mana value 3 or less
//! Gatling Blaster — Whenever this Vehicle attacks, it deals 5 damage to each opponent.
//! Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReaverTitan
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &mana_value_at_most(3),
            ))],
        }),
        whenever_attacks(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(5),
        }),
        Ability::crew(4),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .flavor_words(&[
        FlavorWord::new(0, "Void Shields"),
        FlavorWord::new(1, "Gatling Blaster"),
    ])
    .card();
