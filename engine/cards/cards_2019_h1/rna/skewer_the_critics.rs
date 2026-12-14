// Generated from the card store by `just card header`: notes go below the end marker.
//! Skewer the Critics {2}{R}
//! Sorcery
//!
//! Spectacle {R} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
//! Skewer the Critics deals 3 damage to any target.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkewerTheCritics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .casting(&[CastingOption::keyed(CostKeyword::Spectacle, mana("{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKEWER: &str = Card::SkewerTheCritics;

    pub const SCENARIOS: &[Scenario] = &[
        // After Lightning Bolt hits the opponent, the spectacle cost {R} is offered, and
        // Skewer the Critics deals 3 more damage to the opponent.
        Scenario::new("cast for its spectacle cost after the opponent lost life, it deals 3")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::LightningBolt, SKEWER])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                Action::Cast {
                    player: P0,
                    card: SKEWER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets_player(THEM),
                Resolve,
                THEM.life(14),
                ME.tapped(Card::Mountain, 2),
            ]),
        // With no life lost this turn only the mana cost is offered: cast it, or pass.
        Scenario::new("with no life lost, only its mana cost is offered")
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[SKEWER])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2),
                ME.casts(SKEWER),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.tapped(Card::Mountain, 3),
            ]),
        // The opponent lost 3 and gained 3, so their life total is back where it started, and
        // spectacle is still offered: it asks whether life was lost, not the net change.
        Scenario::new("spectacle is offered after the opponent lost life and gained it back")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::LightningBolt, Card::Oust, SKEWER])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(Card::Oust),
                Resolve,
                THEM.life(20),
                Action::Cast {
                    player: P0,
                    card: SKEWER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
    ];
}
