// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Exhaustion {2}{W}{W}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Enchanted player can't cast more than one spell each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfExhaustion
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::rule_change(&RuleChange {
            players: Players::Enchanted,
            what: Governed::SpellCap {
                spells: Filter::Any,
                limit: 1,
            },
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfExhaustion;

    const fn castable(player: Player, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: player.seat(),
            zone: Zone::Hand,
            card: Prop::ColorlessCreature,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the enchanted player casts one spell each turn and you cast more")
                .battlefield(P0, &[Card::Plains; 4])
                .hand(P0, &[CURSE, Prop::ColorlessCreature])
                .hand(P1, &[Prop::ColorlessCreature; 2])
                .actions(&[
                    ME.casts(CURSE),
                    ME.targets_player(THEM),
                    Resolve,
                    castable(ME, true),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Prop::ColorlessCreature),
                    Resolve,
                    castable(THEM, false),
                ]),
        ];
}
