// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang, the Last Airbender {3}{W}
//! Legendary Creature — Human Avatar Ally, 3/2
//!
//! Flying
//! When Aang enters, airbend up to one other target nonland permanent. (Exile it. While it's
//! exiled, its owner may cast it for {2} rather than its mana cost.)
//! Whenever you cast a Lesson spell, Aang gains lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AangTheLastAirbender
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&airbend(target()))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, nonland()).other()),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Lesson),
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
