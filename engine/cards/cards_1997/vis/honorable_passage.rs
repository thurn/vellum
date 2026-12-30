// Generated from the card store by `just card header`: notes go below the end marker.
//! Honorable Passage {1}{W}
//! Instant
//!
//! The next time a source of your choice would deal damage to any target this turn, prevent that
//! damage. If damage from a red source is prevented this way, Honorable Passage deals that much
//! damage to the source's controller.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonorablePassage
    .abilities(&[Ability::spell().target(&TargetSpec::any_target()).effect(
        &prevent_next_to_target_and_damage_controller_if(&Filter::Colors(Colors::RED)),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PASSAGE: &str = Card::HonorablePassage;
    const BOLT: &str = Card::LightningBolt;
    const GIANT: &str = Card::HillGiant;
    const BEARS: &str = Card::GrizzlyBears;
    const WHITE: &str = Card::Plains;
    const RED: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        // Honorable Passage's damage uses no ability, so the stack is empty after the Bolt.
        Scenario::new("Honorable Passage deals back a red spell's damage to a player")
            .interaction(&[BOLT])
            .battlefield(P0, &[WHITE, WHITE])
            .hand(P0, &[PASSAGE])
            .battlefield(P1, &[RED])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.casts(PASSAGE),
                ME.targets_player(ME),
                Resolve,
                ME.picks(BOLT),
                Resolve,
                ME.life(20),
                THEM.life(17),
                stack(0),
            ]),
        Scenario::new("Honorable Passage protects a creature from a red creature")
            .interaction(&[GIANT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[WHITE, WHITE, BEARS])
            .hand(P0, &[PASSAGE])
            .battlefield(P1, &[GIANT])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(PASSAGE),
                ME.targets(BEARS),
                Resolve,
                ME.picks(GIANT),
                THEM.attacks_with(GIANT),
                ME.chooses(DecisionKind::Blocker, BEARS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.life(17),
                ME.controls(BEARS, 1),
            ]),
        // The damage is prevented all the same, and none is dealt back.
        Scenario::new("Honorable Passage only prevents the damage of a source that is not red")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[WHITE, WHITE])
            .hand(P0, &[PASSAGE])
            .battlefield(P1, &[BEARS])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(PASSAGE),
                ME.targets_player(ME),
                Resolve,
                ME.picks(BEARS),
                THEM.attacks_with(BEARS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.life(20),
            ]),
    ];
}
