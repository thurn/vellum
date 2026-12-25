// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Bomb {4}
//! Artifact
//!
//! At the beginning of your upkeep, put a time counter on this artifact.
//! {1}, {T}, Sacrifice this artifact: This artifact deals damage equal to the number of time
//! counters on it to each creature and each player.
// End of the generated card header.
// Provisional (unread 8613dcaba076, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::TimeBomb
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Time, 1)),
            Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
                .effect(&Effect::DealDamage {
                    to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                    amount: Amount::Counters(Objects::This, CounterKind::Time),
                }),
        ])
        .wordings(&[Wording::of(1).refers(&[(1, Reference::Name), (2, Reference::It)])])
        .card();
