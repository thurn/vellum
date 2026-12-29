// Generated from the card store by `just card header`: notes go below the end marker.
//! Raiding Schemes {3}{R}{G}
//! Enchantment
//!
//! Each noncreature spell you cast has conspire. (As you cast a noncreature spell, you may tap two
//! untapped creatures you control that share a color with it. When you do, copy it and you may
//! choose new targets for the copy. A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaidingSchemes
    .abilities(&[Ability::rule_change(&RuleChange::spells_have_conspire(
        Filter::Not(&Filter::Types(Types::CREATURE)),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Raiding Schemes grants conspire to a green noncreature spell you cast")
                .interaction(&[Card::GiantGrowth])
                .battlefield(
                    P0,
                    &[
                        Card::RaidingSchemes,
                        Card::Forest,
                        Prop::GreenCreature,
                        Prop::GreenCreature,
                    ],
                )
                .hand(P0, &[Card::GiantGrowth])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: Card::GiantGrowth,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    ME.chooses(DecisionKind::ChooseObject, Prop::GreenCreature),
                    ME.targets(Prop::GreenCreature),
                    ME.tapped(Prop::GreenCreature, 2),
                    Resolve,
                    Resolve,
                ]),
        ];
}
