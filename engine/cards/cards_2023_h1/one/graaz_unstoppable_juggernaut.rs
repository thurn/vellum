// Generated from the card store by `just card header`: notes go below the end marker.
//! Graaz, Unstoppable Juggernaut {8}
//! Legendary Artifact Creature — Juggernaut, 7/5
//!
//! Juggernauts you control attack each combat if able.
//! Juggernauts you control can't be blocked by Walls.
//! Other creatures you control have base power and toughness 5/3 and are Juggernauts in addition to
//! their other creature types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Juggernauts you control", which the first two abilities are about: Graaz itself, the creatures
/// its last ability makes Juggernauts, and any other Juggernaut.
const YOUR_JUGGERNAUTS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Juggernaut),
    yours(),
]));

pub static CARD: CardDef = Printed::GraazUnstoppableJuggernaut
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(YOUR_JUGGERNAUTS),
            when: When::AsUsual,
        }),
        Ability::rule_change(&blocked_by(
            YOUR_JUGGERNAUTS,
            BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(creature_you_control())),
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(3)),
                Modification::AddSubtype(Subtype::Juggernaut),
            ],
        }),
    ])
    .card();
