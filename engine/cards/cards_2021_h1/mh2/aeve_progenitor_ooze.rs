// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeve, Progenitor Ooze {2}{G}{G}{G}
//! Legendary Creature — Ooze, 2/2
//!
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. Copies become
//! tokens.)
//! Aeve isn't legendary if it's a token.
//! Aeve enters with a +1/+1 counter on it for each other Ooze you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_LEGENDARY: LayerSpec = LayerSpec {
    affected: this(),
    condition: Some(Condition::Is(this(), Filter::Token)),
    modifications: &[Modification::RemoveSupertypes(Supertypes::LEGENDARY)],
};

pub static CARD: CardDef = Printed::AeveProgenitorOoze
    .abilities(&[
        Ability::storm(),
        Ability::static_ability(&NOT_LEGENDARY),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Ooze),
                Filter::Whose(&Players::You),
            ])))),
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AEVE: &str = Card::AeveProgenitorOoze;
    const SPIKE: &str = Card::LavaSpike;

    pub const SCENARIOS: &[Scenario] = &[
        // Two spells before it make two copies, which become tokens (see CR 707.10f). No two of
        // the three are legendary with one name, so all of them stay (see CR 704.5j).
        Scenario::new("its storm copies become tokens that the legend rule leaves alone")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .interaction(&[SPIKE])
            .hand(P0, &[AEVE, SPIKE, SPIKE])
            .library(P0, &[Card::Plains; 4])
            .library(P1, &[Card::Plains; 4])
            .actions(&[
                ME.casts(SPIKE),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(SPIKE),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(AEVE),
                Resolve,
                stack(3),
                Resolve,
                ME.controls(AEVE, 1),
                Resolve,
                ME.controls(AEVE, 2),
                Resolve,
                ME.controls(AEVE, 3),
            ]),
    ];
}
