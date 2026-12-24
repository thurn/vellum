// Generated from the card store by `just card header`: notes go below the end marker.
//! Bumbleflower's Sharepot {2}
//! Artifact
//!
//! When this artifact enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! {5}, {T}, Sacrifice this artifact: Destroy target nonland permanent. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 9a436e359951, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::BumbleflowersSharepot
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
    ])
    .card()
    .creating(&[&FOOD]);
