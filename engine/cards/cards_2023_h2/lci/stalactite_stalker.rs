// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalactite Stalker {B}
//! Creature — Goblin Rogue, 1/1
//!
//! Menace
//! At the beginning of your end step, if you descended this turn, put a +1/+1 counter on this
//! creature. (You descended if a permanent card was put into your graveyard from anywhere.)
//! {2}{B}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is this
//! creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalactiteStalker
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Power(Objects::This),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
