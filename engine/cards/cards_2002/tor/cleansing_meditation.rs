// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleansing Meditation {1}{W}{W}
//! Sorcery
//!
//! Destroy all enchantments.
//! Threshold — If there are seven or more cards in your graveyard, instead destroy all
//! enchantments, then return all cards in your graveyard destroyed this way to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

const ENCHANTMENTS: Objects = permanents(Filter::Types(Types::ENCHANTMENT));

pub static CARD: CardDef = Printed::CleansingMeditation
    .abilities(&[Ability::spell().effect(&if_else(
        THRESHOLD,
        &sequence(&[
            destroy(ENCHANTMENTS),
            return_to_battlefield(matching(
                &Objects::DestroyedBySpell,
                Filter::Owned(&Players::You),
            )),
        ]),
        &destroy(ENCHANTMENTS),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
