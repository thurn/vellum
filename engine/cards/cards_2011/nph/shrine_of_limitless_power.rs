// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrine of Limitless Power {3}
//! Artifact
//!
//! At the beginning of your upkeep and whenever you cast a black spell, put a charge counter on
//! this artifact.
//! {4}, {T}, Sacrifice this artifact: Target player discards a card for each charge counter on this
//! artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = Trigger::casts(Players::You, Filter::Colors(Colors::BLACK));
const EVENT_TRIGGER_1: Trigger =
    Trigger::step(TurnStep::Upkeep, Players::You).also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::ShrineOfLimitlessPower
    .abilities(&[
        Ability::triggered(&EVENT_TRIGGER_1).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&Effect::Discard {
                player: target_player(),
                count: Amount::Counters(Objects::This, CounterKind::Charge),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
