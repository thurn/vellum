// Generated from the card store by `just card header`: notes go below the end marker.
//! Joo Dee, One of Many {1}{B}
//! Creature — Human Advisor, 2/2
//!
//! {B}, {T}: Surveil 1. Create a token that's a copy of this creature, then sacrifice an artifact
//! or creature. Activate only as a sorcery. (To surveil 1, look at the top card of your library.
//! You may put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static COPY_AND_SACRIFICE: Effect = sequence(&[
    surveil(you(), 1),
    create_copy(you(), this()),
    sacrifice_chosen(
        you(),
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        1,
    ),
]);

pub static CARD: CardDef = Printed::JooDeeOneOfMany
    .abilities(
        &[Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .effect(&COPY_AND_SACRIFICE)
            .as_a_sorcery()],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JOO_DEE: &str = Card::JooDeeOneOfMany;
    const THOPTER: &str = Card::Ornithopter;

    pub const SCENARIOS: &[Scenario] = &[
        // The ability surveils, creates a copy of Joo Dee, and then its controller sacrifices
        // an artifact or creature of their choice.
        Scenario::new("surveils, copies itself and sacrifices an artifact")
            .battlefield(P0, &[JOO_DEE, THOPTER, Card::Swamp])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(JOO_DEE, 0),
                Resolve,
                ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                ME.picks(THOPTER),
                ME.controls(JOO_DEE, 2),
                ME.has(Zone::Graveyard, THOPTER, 1),
            ]),
    ];
}
