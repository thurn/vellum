// Generated from the card store by `just card header`: notes go below the end marker.
//! Extraordinary Journey {X}{X}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, exile up to X target creatures. For each of those cards, its owner
//! may play it for as long as it remains exiled.
//! Whenever one or more nontoken creatures enter, if one or more of them entered from exile or was
//! cast from exile, you draw a card. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ExtraordinaryJourney
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_x(TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                exile(target()),
                for_each_object(
                    those(),
                    &permit_cast(
                        owner_of(Objects::Each),
                        Objects::Each,
                        Duration::Indefinite,
                        CastTerms::PLAIN.played(),
                    ),
                ),
            ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::EntersFromOrCastFrom(Zone::Exile),
                Subject::A(Filter::All(&[nontoken(), creature()])),
            )
            .batched(),
        )
        .triggers_once_each_turn()
        .effect(&draw(you(), 1)),
    ])
    .card();
