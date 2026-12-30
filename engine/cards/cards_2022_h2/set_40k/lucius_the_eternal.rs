// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucius the Eternal {3}{B}{R}
//! Legendary Creature — Astartes Warrior, 5/3
//!
//! Haste
//! Armour of Shrieking Souls — When Lucius the Eternal dies, exile it and choose target creature an
//! opponent controls. When that creature leaves the battlefield, return this card from exile to the
//! battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::LuciusTheEternal
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ))
            .effect(&sequence(&[
                exile_linked(Objects::TriggeredOnIn(Zone::Graveyard)),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Leaves, Subject::Carried(Filter::Any)).next(),
        )
        .effect(&return_to_battlefield(exiled_with_this())),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
    ])
    .flavor_words(&[FlavorWord::new(0, "Armour of Shrieking Souls")])
    .card();
