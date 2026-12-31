// Generated from the card store by `just card header`: notes go below the end marker.
//! Flooded Woodlands {2}{U}{B}
//! Enchantment
//!
//! Green creatures can't attack unless their controller sacrifices a land of their choice for each
//! green creature they control that's attacking. (This cost is paid as attackers are declared.)
// End of the generated card header.

use crate::prelude::*;

const GREEN_CREATURE: Filter = Filter::All(&[creature(), Filter::Colors(Colors::GREEN)]);

pub static CARD: CardDef = Printed::FloodedWoodlands
    .abilities(&[Ability::rule_change(
        &const {
            RuleChange {
                players: Players::You,
                when: When::AsUsual,
                what: Governed::AttackCostPart {
                    creatures: permanents(GREEN_CREATURE),
                    cost: &CostPart::sacrifice(land()),
                },
            }
        },
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WOODLANDS: &str = Card::FloodedWoodlands;

    pub const SCENARIOS: &[Scenario] = &[
        // The attacking player pays, though the opponent controls Flooded Woodlands.
        Scenario::new(
            "Flooded Woodlands makes an opponent's green attacker cost its controller a land",
        )
        .battlefield(P0, &[Prop::GreenCreature, Card::Mountain, Card::Plains])
        .battlefield(P1, &[WOODLANDS, Card::Island])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::GreenCreature),
            ME.chooses(DecisionKind::ChooseObject, Card::Plains),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Graveyard, Card::Plains, 1),
            ME.has(Zone::Battlefield, Card::Mountain, 1),
            THEM.has(Zone::Battlefield, Card::Island, 1),
            THEM.life(18),
        ]),
        // The cost is of green creatures alone, so the blue one attacks for nothing.
        Scenario::new("Flooded Woodlands leaves creatures of other colors to attack for free")
            .battlefield(
                P0,
                &[
                    WOODLANDS,
                    Prop::GreenCreature,
                    Prop::Vanilla,
                    Card::Mountain,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Battlefield, Card::Mountain, 1),
                THEM.life(18),
            ]),
    ];
}
