// Generated from the card store by `just card header`: notes go below the end marker.
//! Hugh, First of Many {1}{W}{U}{B}
//! Legendary Artifact Creature — Borg, 3/4
//!
//! Artifact spells you cast have replicate {2}{U}. (Whenever you cast an artifact spell, copy it
//! for each time you paid its replicate cost. Each copy becomes a token.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HughFirstOfMany
    .abilities(&[Ability::rule_change(
        &RuleChange::spells_have_replicate_for(Filter::Types(Types::ARTIFACT), mana("{2}{U}")),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // {0} for the Ornithopter and {2}{U} twice. Each copy resolves as a token.
        Scenario::new("Hugh's replicate cost makes two more of an artifact spell")
            .battlefield(
                P0,
                &[
                    Card::HughFirstOfMany,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                ],
            )
            .hand(P0, &[Prop::ColorlessCreature])
            .actions(&[
                ME.casts(Prop::ColorlessCreature),
                ME.chooses_number(2),
                ME.tapped(ISLAND, 6),
                stack(2),
                Resolve,
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(Prop::ColorlessCreature, 3),
            ]),
    ];
}
