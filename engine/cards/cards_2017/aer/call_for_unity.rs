// Generated from the card store by `just card header`: notes go below the end marker.
//! Call for Unity {3}{W}{W}
//! Enchantment
//!
//! Revolt — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, put a unity counter on this enchantment.
//! Creatures you control get +1/+1 for each unity counter on this enchantment.
// End of the generated card header.
// Provisional (unread 4906786a7a63, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallForUnity
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .revolt()
            .effect(&add_counters(this(), CounterKind::Unity, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Unity),
                &Amount::Counters(Objects::This, CounterKind::Unity),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
