// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage Extractor {4}{R/P}
//! Artifact
//!
//! ({R/P} can be paid with either {R} or 2 life.)
//! Whenever you cast a spell with {H} in its mana cost, this artifact deals damage equal to that
//! spell's mana value to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RageExtractor
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::HasPhyrexianMana))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaValue(Objects::TriggeredOn),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXTRACTOR: &str = Card::RageExtractor;

    pub const SCENARIOS: &[Scenario] = &[
        // The second Extractor's {R/P} makes the first one trigger; a {1}{U} creature spell
        // does not.
        Scenario::new("Rage Extractor deals the mana value of a Phyrexian spell as damage")
            .hand(P0, &[EXTRACTOR, Prop::Vanilla])
            .battlefield(
                P0,
                &[
                    EXTRACTOR,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(EXTRACTOR),
                // Pays {R/P} with mana, not life.
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                THEM.life(15),
                Resolve,
                ME.casts(Prop::Vanilla),
                stack(1),
                Resolve,
                THEM.life(15),
            ]),
    ];
}
