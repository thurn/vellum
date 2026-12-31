// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulcoil Viper {2}{B}
//! Creature — Snake, 2/3
//!
//! {B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the
//! battlefield with a finality counter on it. Activate only as a sorcery. (If a creature with a
//! finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (unread 3703fbc43d8c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::SoulcoilViper
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A creature returned by Soulcoil Viper is exiled instead of dying")
            .interaction(&[Card::Murder, Card::WalkingCorpse])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::SoulcoilViper,
                ],
            )
            .hand(P0, &[Card::Murder])
            .graveyard(P0, &[Card::WalkingCorpse])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::SoulcoilViper, 0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Murder),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::SoulcoilViper,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::SoulcoilViper),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::WalkingCorpse,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::WalkingCorpse),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::WalkingCorpse),
                    count: 1,
                }),
            ]),
        Scenario::new("A creature returned by Soulcoil Viper can be returned to hand")
            .interaction(&[Card::UndergroundSea, Card::Unsummon, Card::WalkingCorpse])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::SoulcoilViper,
                ],
            )
            .hand(P0, &[Card::Unsummon])
            .graveyard(P0, &[Card::WalkingCorpse])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::SoulcoilViper, 0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Unsummon),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::SoulcoilViper,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::SoulcoilViper),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::WalkingCorpse,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(Card::WalkingCorpse),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::WalkingCorpse),
                    count: 0,
                }),
            ]),
    ];
}
