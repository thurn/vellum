// Generated from the card store by `just card header`: notes go below the end marker.
//! Cataclysmic Prospecting {X}{R}{R}
//! Sorcery
//!
//! Cataclysmic Prospecting deals X damage to each creature. For each mana from a Desert spent to
//! cast this spell, create a tapped Treasure token.
// End of the generated card header.
// Provisional (unread fce10e7aa3ba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CataclysmicProspecting
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::X,
        },
        create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::ManaSpentFrom {
                objects: Objects::This,
                from: Subtype::Desert,
            },
            Arrival::TAPPED,
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&TREASURE]);
