// Generated from the card store by `just card header`: notes go below the end marker.
//! Tornado {4}{G}
//! Enchantment
//!
//! Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! {2}{G}, Pay 3 life for each velocity counter on this enchantment: Destroy target permanent and
//! put a velocity counter on this enchantment. Activate only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LIFE: Amount = Amount::Times(3, &Amount::Counters(Objects::This, CounterKind::Velocity));

pub static CARD: CardDef = Printed::Tornado
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{G}"))),
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::LifeFor(&LIFE)]))
            .target(&TargetSpec::permanent(Filter::All(&[])))
            .effect(&sequence(&[
                destroy(target()),
                add_counters(this(), CounterKind::Velocity, 1),
            ]))
            .once_each_turn(),
    ])
    .card();
