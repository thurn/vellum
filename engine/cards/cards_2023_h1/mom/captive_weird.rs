// Generated from the card store by `just card header`: notes go below the end marker.
//! Captive Weird {U}
//! Creature — Weird, 1/3
//!
//! Defender
//! {3}{R/P}: Transform this creature. Activate only as a sorcery. ({R/P} can be paid with either
//! {R} or 2 life.)
//!
//! Compleated Conjurer
//! Creature — Phyrexian Weird, 3/3
//!
//! When this creature transforms into Compleated Conjurer, exile the top card of your library.
//! Until the end of your next turn, you may play that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::CaptiveWeird,
    PrintedShape::CaptiveWeird,
    &[
        Printed::CaptiveWeird
            .keywords(Keywords::DEFENDER)
            .abilities(&[Ability::activated(Cost::mana(mana("{R/P}{3}")))
                .as_a_sorcery()
                .effect(&transform(this()))]),
        Printed::CompleatedConjurer
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]))])
            .wordings(&[Wording::of(0).refers(&[
                (1, Reference::Name),
                (2, Reference::That(ReferenceNoun::Card)),
            ])]),
    ],
);
