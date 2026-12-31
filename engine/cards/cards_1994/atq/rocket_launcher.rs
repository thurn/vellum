// Generated from the card store by `just card header`: notes go below the end marker.
//! Rocket Launcher {4}
//! Artifact
//!
//! {2}: This artifact deals 1 damage to any target. Destroy this artifact at the beginning of the
//! next end step. Activate only if you've controlled this artifact continuously since the beginning
//! of your most recent turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RocketLauncher
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::any_target())
            .only_if(&Condition::ControlledSinceYourTurnBegan)
            .effect(&sequence(&[deal_damage_to_any_target(1), delay(1)])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LAUNCHER: &str = Card::RocketLauncher;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It can't be used until the turn after it came, and goes at that end step")
            .battlefield(P0, &[Card::Mountain; 6])
            .hand(P0, &[LAUNCHER])
            .actions(&[
                ME.casts(LAUNCHER),
                Resolve,
                ME.can_activate(LAUNCHER, false),
                advance_to(3, TurnStep::PrecombatMain),
                ME.can_activate(LAUNCHER, true),
                ME.activates(LAUNCHER, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.activates(LAUNCHER, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                ME.controls(LAUNCHER, 1),
                advance_to(3, TurnStep::End),
                stack(2),
                Resolve,
                Resolve,
                ME.controls(LAUNCHER, 0),
            ]),
        Scenario::new("A player who has just gained control of it can't use it")
            .interaction(&[Card::StealArtifact])
            .battlefield(P0, &[LAUNCHER, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Card::Island; 6])
            .hand(P1, &[Card::StealArtifact])
            .actions(&[
                ME.can_activate(LAUNCHER, true),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::StealArtifact),
                Resolve,
                THEM.controls(LAUNCHER, 1),
                THEM.can_activate(LAUNCHER, false),
            ]),
    ];
}
