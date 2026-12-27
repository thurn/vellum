// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrine of Piercing Vision {2}
//! Artifact
//!
//! At the beginning of your upkeep and whenever you cast a blue spell, put a charge counter on this
//! artifact.
//! {T}, Sacrifice this artifact: Look at the top X cards of your library, where X is the number of
//! charge counters on this artifact. Put one of those cards into your hand and the rest on the
//! bottom of your library in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = Trigger::casts(Players::You, Filter::Colors(Colors::BLUE));
const EVENT_TRIGGER_1: Trigger =
    Trigger::step(TurnStep::Upkeep, Players::You).also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::ShrineOfPiercingVision
    .abilities(&[
        Ability::triggered(&EVENT_TRIGGER_1).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(tap_and_sacrifice())
            .where_x()
            .effect(&dig_looking(
                you(),
                Amount::Counters(Objects::This, CounterKind::Charge),
                taken_into_hand(1),
                LibraryRest::Bottom(LibraryOrder::Any),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
