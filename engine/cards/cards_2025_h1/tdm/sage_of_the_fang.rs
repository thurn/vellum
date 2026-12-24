// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of the Fang {2}{G}
//! Creature — Human Druid, 2/2
//!
//! When this creature enters, put a +1/+1 counter on target creature.
//! Renew — {3}{G}, Exile this card from your graveyard: Put a +1/+1 counter on target creature,
//! then double the number of +1/+1 counters on that creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfTheFang
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{3}{G}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            double_counters(target(), CounterKind::PlusOne),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Renew")])
    .card();
