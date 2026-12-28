// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Reproach {2}{W}
//! Instant
//!
//! Choose target opponent. Until that player's next turn, they gain protection from everything and
//! their life total can't change. All nonland permanents they control phase out. (While they're
//! phased out, they're treated as though they don't exist. They phase in before that player untaps
//! during their next untap step.)
//! Exile Teferi's Reproach.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisReproach
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: target_player(),
                    what: Governed::Player(
                        PlayerRules::LIFE_CANT_CHANGE
                            .union(PlayerRules::PROTECTION_FROM_EVERYTHING),
                    ),
                    when: When::AsUsual,
                },
                Duration::UntilTheirNextTurn(&target_player()),
            ),
            phase_out(permanents_controlled_by(&target_player(), nonland())),
            exile(this()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REPROACH: &str = Card::TeferisReproach;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Teferi's Reproach ends as the target's next turn begins, not its controller's",
    )
    .interaction(&[BOLT])
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[Card::Plains, Card::Plains, Card::Plains, Card::Mountain],
    )
    .hand(P0, &[REPROACH, BOLT])
    .battlefield(P1, &[Prop::Vanilla, Card::Island])
    .library(P1, &[Card::Island; 3])
    .actions(&[
        ME.casts(REPROACH),
        Resolve,
        ME.has(Zone::Exile, REPROACH, 1),
        THEM.controls(Prop::Vanilla, 0),
        THEM.controls(Card::Island, 1),
        advance_to(2, TurnStep::Upkeep),
        THEM.controls(Prop::Vanilla, 1),
        THEM.passes(),
        ME.casts(BOLT),
        ME.targets_player(THEM),
        THEM.life(17),
    ])];
}
