// Generated from the card store by `just card header`: notes go below the end marker.
//! Mists of Lórien {2}{U}
//! Sorcery
//!
//! Replicate {U} (When you cast this spell, copy it for each time you paid its replicate cost. You
//! may choose new targets for the copies.)
//! Return target nonland permanent and each other nonland permanent with the same mana value as
//! that permanent to their owners' hands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const OTHERS: Objects = Objects::Other(&permanents(Filter::All(&[
    nonland(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::Equal,
        StatValue::Amount(&Amount::ManaValue(THAT)),
    ),
])));

pub static CARD: CardDef = Printed::MistsOfLorien
    .casting(&[CastingOption::Replicate {
        cost: mana("{U}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::permanent(nonland()))
            .effect(&return_to_hand(Objects::And(&THAT, &OTHERS))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Mists of Lórien returns every nonland permanent with the target's mana value",
    )
    .hand(P0, &[Card::MistsOfLorien])
    .battlefield(
        P0,
        &[Card::Island, Card::Island, Card::Island, Prop::Vanilla],
    )
    .battlefield(P1, &[Prop::Vanilla, Prop::ColorlessCreature, Card::Forest])
    .actions(&[
        ME.casts(Card::MistsOfLorien),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.has(Zone::Hand, Prop::Vanilla, 1),
        THEM.has(Zone::Hand, Prop::Vanilla, 1),
        THEM.controls(Prop::ColorlessCreature, 1),
        THEM.controls(Card::Forest, 1),
    ])];
}
