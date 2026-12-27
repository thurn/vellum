// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Misfortunes {4}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of your upkeep, you may search your library for a Curse card that doesn't have
//! the same name as a Curse attached to enchanted player, put it onto the battlefield attached to
//! that player, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CURSES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Curse),
    Filter::AttachedToPlayer(&Players::Enchanted),
]));

pub static CARD: CardDef = Printed::CurseOfMisfortunes
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Curse),
                    Filter::Not(&Filter::SameNameAs(&THEIR_CURSES)),
                ]),
                Found::OntoBattlefieldAttachedToPlayer(Players::Enchanted),
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfMisfortunes;
    const OTHER: &str = Card::CurseOfBloodletting;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("it puts a Curse from the library onto the enchanted player")
            .interaction(&[OTHER])
            .battlefield(P0, &[Card::Swamp; 5])
            .hand(P0, &[CURSE])
            .library(P0, &[OTHER, Card::Swamp, Card::Swamp, Card::Swamp])
            .library(P1, &[Card::Forest; 4])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.chooses(DecisionKind::ChooseUpTo, OTHER),
                ME.has(Zone::Battlefield, OTHER, 1),
            ]),
        Scenario::new("a destroyed Curse of Misfortunes still finds a new Curse for its player")
            .interaction(&[
                OTHER,
                Card::CurseOfShakenFaith,
                Card::Disenchant,
                Card::FlameRift,
            ])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Card::Plains; 2])
            .hand(P0, &[CURSE, Card::CurseOfShakenFaith, Card::FlameRift])
            .hand(P1, &[Card::Disenchant])
            .library(P0, &[OTHER, Card::CurseOfShakenFaith, Card::Swamp])
            .library(P1, &[Card::Forest; 4])
            .actions(&[
                ME.casts(Card::CurseOfShakenFaith),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.passes(),
                THEM.casts(Card::Disenchant),
                THEM.targets(CURSE),
                Resolve,
                ME.has(Zone::Graveyard, CURSE, 1),
                Resolve,
                ME.yes(),
                // Only Curse of Bloodletting and the option to find nothing remain.
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.picks_up_to(OTHER),
                ME.controls(OTHER, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Card::FlameRift),
                Resolve,
                ME.life(16),
                THEM.life(12),
            ]),
        // The only Curse in the library shares its name with one already on that player.
        Scenario::new("it finds no Curse the enchanted player already has")
            .interaction(&[OTHER])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[CURSE, OTHER])
            .library(P0, &[OTHER, Card::Swamp, Card::Swamp, Card::Swamp])
            .library(P1, &[Card::Forest; 4])
            .actions(&[
                ME.casts(OTHER),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.has(Zone::Battlefield, OTHER, 1),
            ]),
    ];
}
