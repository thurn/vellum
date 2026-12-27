// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur War Shaman {4}{G}{G}
//! Creature — Human Shaman, 4/5
//!
//! When this creature enters, manifest the top card of your library. (Put that card onto the
//! battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a
//! creature card.)
//! Whenever a permanent you control is turned face up, if it's a creature, you may have it fight
//! target creature you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever a permanent you control is turned face up".
const YOUR_PERMANENT_TURNED_UP: Trigger = Trigger::of(
    TriggerEvent::TurnedFaceUp,
    Subject::A(Filter::Whose(&Players::You)),
);

pub static CARD: CardDef = Printed::TemurWarShaman
    .abilities(&[
        when_enters(&Effect::manifest_top(&Players::You, 1)),
        Ability::triggered(&YOUR_PERMANENT_TURNED_UP)
            .only_if(&Condition::Is(
                Objects::TriggeredOn,
                Filter::Types(Types::CREATURE),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&yours())]),
            ))
            .effect(&may(you(), &fight(Objects::TriggeredOn, target()))),
    ])
    .card();
