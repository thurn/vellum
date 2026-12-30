// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault 13: Dweller's Journey {3}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — For each player, exile up to one other target enchantment or creature that player controls
//! until this Saga leaves the battlefield.
//! II — You gain 2 life and scry 2.
//! III — Return two cards exiled with this Saga to the battlefield under their owners' control and
//! put the rest on the bottom of their owners' libraries.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vault13DwellersJourney
    .abilities(&[
        Ability::chapter(1)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Types(Types::CREATURE),
                    ]),
                )
                .other()
                .for_each_player(),
            )
            .effect(&exile_until_this_leaves(target())),
        Ability::chapter(2).effect(&sequence(&[gain_life(you(), 2), scry(you(), 2)])),
        Ability::chapter(3).effect(&sequence(&[
            choose_cards_among(you(), Objects::ExiledWithThis, 2),
            put_into_library(
                Objects::ExceptThose(&Objects::ExiledWithThis),
                LibraryPosition::Bottom,
            ),
            return_to_battlefield(Objects::ExiledWithThis),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VAULT: &str = Card::Vault13DwellersJourney;

    /// Three seats, so that chapter one exiles a creature of each player and chapter three has a
    /// card left to put on a library.
    const THREE: Scenario = Scenario::setup()
        .seats(3)
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::GrizzlyBears,
            ],
        )
        .battlefield(P1, &[Card::HillGiant])
        .battlefield(P2, &[Card::GloriousAnthem])
        .hand(P0, &[VAULT])
        .library(P0, &[Card::Plains; 8])
        .library(P1, &[Card::Swamp; 8])
        .library(P2, &[Card::Island; 8]);

    pub const SCENARIOS: &[Scenario] = &[
        THREE
            .titled("Chapter three returns two exiled cards and bottoms the third")
            .interaction(&[Card::GloriousAnthem])
            .actions(&[
                ME.casts(VAULT),
                Resolve,
                ME.target_count(3),
                ME.targets(Card::GrizzlyBears),
                ME.targets(Card::HillGiant),
                Resolve,
                ME.has(Zone::Exile, Card::GrizzlyBears, 1),
                Player(P1).has(Zone::Exile, Card::HillGiant, 1),
                Player(P2).has(Zone::Exile, Card::GloriousAnthem, 1),
                advance_to(4, TurnStep::PrecombatMain),
                Resolve,
                ME.done_picking(),
                ME.life(22),
                advance_to(7, TurnStep::PrecombatMain),
                Resolve,
                ME.picks(Card::GrizzlyBears),
                ME.picks(Card::HillGiant),
                ME.controls(Card::GrizzlyBears, 1),
                Player(P1).controls(Card::HillGiant, 1),
                Player(P2).has(Zone::Library, Card::GloriousAnthem, 1),
            ]),
        THREE
            .titled("The exiled cards return when Vault 13 leaves before chapter three")
            .interaction(&[Card::GloriousAnthem, Card::Disenchant])
            .hand(P0, &[VAULT, Card::Disenchant])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::GrizzlyBears,
                ],
            )
            .actions(&[
                ME.casts(VAULT),
                Resolve,
                ME.target_count(2),
                ME.targets(Card::GrizzlyBears),
                ME.targets(Card::HillGiant),
                Resolve,
                ME.casts(Card::Disenchant),
                ME.targets(VAULT),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                Player(P1).controls(Card::HillGiant, 1),
            ]),
        THREE
            .titled("A card that left exile is not among those chapter three returns")
            .interaction(&[Card::GloriousAnthem, Card::PullFromEternity])
            .hand(P0, &[VAULT, Card::PullFromEternity])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::GrizzlyBears,
                ],
            )
            .actions(&[
                ME.casts(VAULT),
                Resolve,
                ME.target_count(3),
                ME.targets(Card::GrizzlyBears),
                ME.targets(Card::HillGiant),
                Resolve,
                ME.casts(Card::PullFromEternity),
                ME.targets(Card::HillGiant),
                Resolve,
                advance_to(4, TurnStep::PrecombatMain),
                Resolve,
                ME.done_picking(),
                advance_to(7, TurnStep::PrecombatMain),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                Player(P2).controls(Card::GloriousAnthem, 1),
                Player(P1).has(Zone::Graveyard, Card::HillGiant, 1),
            ]),
    ];
}
