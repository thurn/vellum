// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden Urn {1}
//! Artifact
//!
//! At the beginning of your upkeep, you may put a charge counter on this artifact.
//! {T}, Sacrifice this artifact: You gain life equal to the number of charge counters on this
//! artifact.
// End of the generated card header.
// Provisional (unread 1b7820a782d7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenUrn
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Charge, 1))),
        Ability::activated(tap_and_sacrifice()).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Counters(Objects::This, CounterKind::Charge),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
