// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneyard Mycodrax {2}{B}
//! Creature — Fungus, */*
//!
//! Boneyard Mycodrax's power and toughness are each equal to the number of other creature cards in
//! your graveyard.
//! Scavenge {4}{B} ({4}{B}, Exile this card from your graveyard: Put a number of +1/+1 counters
//! equal to this card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneyardMycodrax
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&Objects::Other(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                ))),
                &Amount::Count(&Objects::Other(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                ))),
            )],
        }),
        Ability::scavenge(mana("{4}{B}")),
    ])
    .card();
