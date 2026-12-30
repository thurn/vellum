// Generated from the card store by `just card header`: notes go below the end marker.
//! Acolyte Hybrid {2}{R}
//! Creature — Tyranid Human, 2/2
//!
//! Heavy Rock Cutter — Whenever this creature attacks, destroy up to one target artifact. If an
//! artifact is destroyed this way, its controller draws a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcolyteHybrid
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(
                    Amount::DestroyedThisWay,
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(controller_of(target()), 1),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Heavy Rock Cutter")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HYBRID: &str = Card::AcolyteHybrid;
    const THOPTER: &str = Card::Ornithopter;
    const MYR: &str = Card::DarksteelMyr;

    const TABLE: Scenario = Scenario::setup()
        .battlefield(P0, &[HYBRID])
        .battlefield(P1, &[THOPTER, MYR])
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("Acolyte Hybrid destroys an artifact and its controller draws")
            .actions(&[
                ME.attacks_with(HYBRID),
                ME.target_count(1),
                ME.targets(THOPTER),
                Resolve,
                THEM.has(Zone::Graveyard, THOPTER, 1),
                THEM.has(Zone::Hand, Card::Island, 1),
            ]),
        TABLE
            .titled("Acolyte Hybrid draws nothing for an indestructible artifact")
            .interaction(&[MYR])
            .actions(&[
                ME.attacks_with(HYBRID),
                ME.target_count(1),
                ME.targets(MYR),
                Resolve,
                THEM.controls(MYR, 1),
                THEM.has(Zone::Hand, Card::Island, 0),
            ]),
    ];
}
