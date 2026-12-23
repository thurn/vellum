// Generated from the card store by `just card header`: notes go below the end marker.
//! Haliya, Ascendant Cadet {2}{G}{W}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Whenever Haliya enters or attacks, put a +1/+1 counter on target creature you control.
//! Whenever one or more creatures you control with +1/+1 counters on them deal combat damage to a
//! player, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static GROW: Effect = add_counters(target(), CounterKind::PlusOne, 1);

pub static CARD: CardDef = Printed::HaliyaAscendantCadet
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&GROW),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&GROW)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[creature(), yours(), with_counter(CounterKind::PlusOne)]),
            Players::EachPlayer,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
