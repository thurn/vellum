// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartless Conscription {6}{B}{B}
//! Sorcery
//!
//! Exile all creatures. For each card exiled this way, you may play that card for as long as it
//! remains exiled, and mana of any type can be spent to cast that spell. Exile Heartless
//! Conscription.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartlessConscription
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(permanents(Filter::Types(Types::CREATURE))),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.played().any_mana(),
        ),
        exile(this()),
    ]))])
    .card();
