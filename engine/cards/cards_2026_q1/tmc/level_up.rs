// Generated from the card store by `just card header`: notes go below the end marker.
//! Level Up {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, put a +1/+1 counter on enchanted creature.
//! Enchanted creature has "Whenever this creature attacks, double the number of +1/+1 counters on
//! it. Then if it has power 10 or greater, draw a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LevelUp
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[Wording::of_grant(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It), (1, Reference::It)])])
    .grants(&[whenever_attacks(&sequence(&[
        double_counters(this(), CounterKind::PlusOne),
        if_then(
            Condition::Compare(
                Amount::Power(Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(10),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .card();
