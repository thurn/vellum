// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Avenger {2}{G}
//! Creature — Human Druid, 3/1
//!
//! Trample
//! Threshold — {1}{G}: Regenerate this creature. Activate only if there are seven or more cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 9a0a21727baf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanAvenger
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .only_if(&Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ))
        .effect(&regenerate(this()))])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
