// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Designs {1}{B}
//! Enchantment
//!
//! {2}: Put a plot counter on this enchantment. Any player may activate this ability.
//! When there are five or more plot counters on this enchantment, sacrifice it. If you do, destroy
//! up to two target creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadlyDesigns
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}")))
            .effect(&add_counters(Objects::This, CounterKind::Plot, 1))
            .any_player(),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Plot),
            Comparison::AtLeast,
            Amount::Fixed(5),
        )))
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            if_then(Condition::Did, &destroy(target())),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
