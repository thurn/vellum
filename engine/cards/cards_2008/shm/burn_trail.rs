// Generated from the card store by `just card header`: notes go below the end marker.
//! Burn Trail {3}{R}
//! Sorcery
//!
//! Burn Trail deals 3 damage to any target.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it and you may choose a new target for the copy.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurnTrail
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .casting(&[CastingOption::Conspire])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAIL: &str = Card::BurnTrail;
    const CONSPIRED: Action = Action::Cast {
        player: P0,
        card: TRAIL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // Conspired with two red creatures: deals 3 to the opponent and 3 to a creature.
        Scenario::new("Burn Trail conspired deals 3 to opponent and 3 to a creature")
            .interaction(&[Card::GoblinGrappler])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::GoblinGrappler,
                    Card::GoblinGrappler,
                ],
            )
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .hand(P0, &[TRAIL])
            .actions(&[
                CONSPIRED,
                ME.targets_player(THEM),
                ME.tapped(Card::GoblinGrappler, 2),
                stack(2),
                Resolve,
                ME.targets(Prop::GreenWhiteCreature),
                stack(2),
                Resolve,
                THEM.controls(Prop::GreenWhiteCreature, 0),
                Resolve,
                THEM.life(17),
            ]),
        // One red and one green creature cannot pay conspire for a red spell.
        Scenario::new("Burn Trail with one red and one green creature is not conspired")
            .interaction(&[Card::GoblinGrappler])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::GoblinGrappler,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[TRAIL])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2),
                ME.casts(TRAIL),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                THEM.life(17),
                ME.tapped(Card::GoblinGrappler, 0),
                ME.tapped(Prop::GreenCreature, 0),
            ]),
        // Conspire's copy is not cast, so an extort permanent triggers once.
        Scenario::new("Burn Trail conspired triggers extort once")
            .interaction(&[Card::GoblinGrappler, Card::BasilicaScreecher])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::GoblinGrappler,
                    Card::GoblinGrappler,
                    Card::BasilicaScreecher,
                ],
            )
            .hand(P0, &[TRAIL])
            .actions(&[
                CONSPIRED,
                ME.targets_player(THEM),
                ME.chooses(DecisionKind::TriggerOrder, Card::BasilicaScreecher),
                stack(3),
                Resolve,
                ME.targets_player(THEM),
                stack(3),
                Resolve,
                Resolve,
                ME.yes(),
                stack(1),
                Resolve,
                THEM.life(13),
                ME.life(21),
            ]),
    ];
}
