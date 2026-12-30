// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Bottle {2}
//! Artifact
//!
//! {3}, {T}: Put an elixir counter on this artifact.
//! {T}, Remove all elixir counters from this artifact: You gain 2 life for each elixir counter
//! removed this way.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceBottle
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Elixir,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_all(CounterKind::Elixir),
        ]))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::Paid(PaidAmount::CountersPaid)),
        }),
    ])
    .card();
