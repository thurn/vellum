// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryoshatter {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -5/-0.
//! When enchanted creature becomes tapped or is dealt damage, destroy it.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Destroy it": the creature that became tapped or was dealt damage.
static DESTROY_IT: Effect = destroy(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::Cryoshatter
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-5, 0)],
        }),
        Ability::triggered(&Trigger::becomes_tapped(Subject::AttachedTo)).effect(&DESTROY_IT),
        Ability::triggered(&Trigger::is_dealt_damage(Subject::AttachedTo, false))
            .effect(&DESTROY_IT),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Cryoshatter destroys its creature when Shock damages it")
                .interaction(&[Card::CentaurCourser, Card::VolcanicIsland, Card::Shock])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::CentaurCourser,
                        Card::VolcanicIsland,
                        Card::VolcanicIsland,
                    ],
                )
                .hand(P0, &[Card::Cryoshatter, Card::Shock])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::Cryoshatter),
                    Action::pass(P0),
                    Action::cast(P0, Card::Shock),
                    Action::choose(P0, DecisionKind::Target, Card::CentaurCourser),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::CentaurCourser),
                        count: 1,
                    }),
                ]),
        ];
}
