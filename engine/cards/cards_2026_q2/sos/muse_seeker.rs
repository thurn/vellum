// Generated from the card store by `just card header`: notes go below the end marker.
//! Muse Seeker {1}{U}
//! Creature — Elf Wizard, 1/2
//!
//! Opus — Whenever you cast an instant or sorcery spell, draw a card. Then discard a card unless
//! five or more mana was spent to cast that spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuseSeeker
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                draw(you(), 1),
                if_then(
                    Condition::Not(&Condition::Compare(
                        Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    )),
                    &discard(you(), 1),
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .flavor_words(&[FlavorWord::new(0, "Opus")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEEKER: &str = Card::MuseSeeker;

    /// You cast Blaze, "Blaze deals X damage to any target", and the opus trigger resolves
    /// above it.
    const fn blazing(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[Card::Blaze])
            .battlefield(
                P0,
                &[
                    SEEKER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::Blaze])
            .library(P0, &[Card::Island; 2])
    }

    pub const SCENARIOS: &[Scenario] = &[
        blazing("with four mana spent you draw and then discard").actions(&[
            ME.casts(Card::Blaze),
            ME.x(3),
            ME.targets_player(THEM),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.has(Zone::Graveyard, Card::Island, 1),
        ]),
        blazing("with five mana spent you keep the card").actions(&[
            ME.casts(Card::Blaze),
            ME.x(4),
            ME.targets_player(THEM),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    ];
}
