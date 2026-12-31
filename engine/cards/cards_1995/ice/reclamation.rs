// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclamation {2}{G}{W}
//! Enchantment
//!
//! Black creatures can't attack unless their controller sacrifices a land of their choice for each
//! black creature they control that's attacking. (This cost is paid as attackers are declared.)
// End of the generated card header.

use crate::prelude::*;

const BLACK_CREATURE: Filter = Filter::All(&[creature(), Filter::Colors(Colors::BLACK)]);

pub static CARD: CardDef = Printed::Reclamation
    .abilities(&[Ability::rule_change(
        &const {
            RuleChange {
                players: Players::You,
                when: When::AsUsual,
                what: Governed::AttackCostPart {
                    creatures: permanents(BLACK_CREATURE),
                    cost: &CostPart::sacrifice(land()),
                },
            }
        },
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RECLAMATION: &str = Card::Reclamation;
    const ZOMBIES: &str = Card::ScatheZombies;

    pub const SCENARIOS: &[Scenario] = &[
        // The attacking player pays, though the opponent controls Reclamation.
        Scenario::new("Reclamation makes an opponent's black attacker cost its controller a land")
            .interaction(&[ZOMBIES])
            .battlefield(P0, &[ZOMBIES, Card::Mountain, Card::Plains])
            .battlefield(P1, &[RECLAMATION, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZOMBIES),
                ME.chooses(DecisionKind::ChooseObject, Card::Plains),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Graveyard, Card::Plains, 1),
                ME.has(Zone::Battlefield, Card::Mountain, 1),
                THEM.has(Zone::Battlefield, Card::Island, 1),
                THEM.life(18),
            ]),
        // The cost is of black creatures alone, so the blue one attacks for nothing.
        Scenario::new("Reclamation leaves creatures of other colors to attack for free")
            .interaction(&[ZOMBIES])
            .battlefield(P0, &[RECLAMATION, ZOMBIES, Prop::Vanilla, Card::Mountain])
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
