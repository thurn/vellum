// Generated from the card store by `just card header`: notes go below the end marker.
//! Foe-Razer Regent {5}{G}{G}
//! Creature — Dragon, 4/5
//!
//! Flying
//! When this creature enters, you may have it fight target creature you don't control.
//! Whenever a creature you control fights, put two +1/+1 counters on it at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoeRazerRegent
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&yours())]),
            ))
            .effect(&may(you(), &fight(this(), target()))),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Fights,
            vellum_card::Subject::A(creature_you_control()),
        ))
        .effect(&delay_with(2, Objects::TriggeredOn)),
        // The delayed ability that the one before it creates.
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&add_counters(Objects::Carried, CounterKind::PlusOne, 2)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
