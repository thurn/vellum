// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Shaken Faith {1}{R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player casts a spell other than the first spell they cast each turn or copies
//! a spell, this Aura deals 2 damage to them.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfShakenFaith
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(
            &const {
                Trigger::casts_or_copies(Players::Enchanted, Filter::Any)
                    .numbered(CastNumber::ByCasterAtLeast(2))
            },
        )
        .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfShakenFaith;
    const FIREBOLT: &str = Card::Firebolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shaken Faith triggers on the enchanted player's second and third spells")
            .interaction(&[FIREBOLT])
            .battlefield(P0, &[Card::Mountain; 2])
            .battlefield(P1, &[Card::Mountain; 3])
            .hand(P0, &[CURSE])
            .hand(P1, &[FIREBOLT; 3])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(FIREBOLT),
                THEM.targets_player(ME),
                stack(1),
                Resolve,
                THEM.life(20),
                THEM.casts(FIREBOLT),
                THEM.targets_player(ME),
                stack(2),
                Resolve,
                THEM.life(18),
                Resolve,
                THEM.casts(FIREBOLT),
                THEM.targets_player(ME),
                stack(2),
                Resolve,
                THEM.life(16),
            ]),
        // Twincast is their first spell of the turn, and the copy it makes isn't cast.
        Scenario::new("Shaken Faith triggers on a copy and not on the first spell that made it")
            .interaction(&[FIREBOLT, Card::Twincast])
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P0, &[CURSE, FIREBOLT])
            .hand(P1, &[Card::Twincast])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(FIREBOLT),
                ME.targets_player(THEM),
                THEM.casts(Card::Twincast),
                stack(2),
                Resolve,
                THEM.targets_player(ME),
                // The Firebolt, its copy and the Curse's ability.
                stack(3),
                Resolve,
                THEM.life(18),
                Resolve,
                ME.life(18),
            ]),
        Scenario::new("Shaken Faith counts a spell cast before it was on the battlefield")
            .interaction(&[FIREBOLT])
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[FIREBOLT, FIREBOLT, CURSE])
            .actions(&[
                ME.casts(FIREBOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(CURSE),
                ME.targets_player(ME),
                Resolve,
                ME.life(20),
                ME.casts(FIREBOLT),
                ME.targets_player(THEM),
                stack(2),
                Resolve,
                ME.life(18),
            ]),
    ];
}
