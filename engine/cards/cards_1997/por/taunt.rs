// Generated from the card store by `just card header`: notes go below the end marker.
//! Taunt {U}
//! Sorcery
//!
//! During target player's next turn, creatures that player controls attack you if able.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Taunt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&change_rule(
            &RuleChange {
                players: target_player(),
                what: Governed::PlayersCreaturesAttackYouIfAble,
                when: When::AsUsual,
            },
            Duration::DuringTheirNextTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BASE: Scenario = Scenario::new("")
        .battlefield(P0, &[Card::Island])
        .hand(P0, &[Card::Taunt]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Taunt makes the target player's creatures attack on their next turn")
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.casts(Card::Taunt),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                // Neither may stay home, so the second is declared unasked.
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.tapped(Prop::Vanilla, 1),
                THEM.tapped(Prop::Flier, 1),
            ]),
        BASE.titled("A haste creature cast after Taunt resolved must attack too")
            .interaction(&[Card::RagingGoblin])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::RagingGoblin])
            .actions(&[
                ME.casts(Card::Taunt),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::RagingGoblin),
                Resolve,
                advance_to(2, TurnStep::PostcombatMain),
                THEM.tapped(Card::RagingGoblin, 1),
                ME.life(19),
            ]),
    ];
}
