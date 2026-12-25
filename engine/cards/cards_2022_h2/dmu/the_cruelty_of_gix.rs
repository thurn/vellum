// Generated from the card store by `just card header`: notes go below the end marker.
//! The Cruelty of Gix {3}{B}{B}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I — Target opponent reveals their hand. You choose a creature or planeswalker card from it. That
//! player discards that card.
//! II — Search your library for a card, put that card into your hand, then shuffle. You lose 3
//! life.
//! III — Put target creature card from a graveyard onto the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::TheCrueltyOfGix
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Types(Types::PLANESWALKER),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
        Ability::chapter(2).effect(&sequence(&[
            search(you(), Filter::Any, Found::ToHand),
            lose_life(you(), 3),
        ])),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .wordings(&[
        Wording::of(0).refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Card)),
        ]),
        Wording::of(1)
            .says_you_at(&[1])
            .joined(&[Join::Stop])
            .refers(&[(0, Reference::That(ReferenceNoun::Card))]),
    ])
    .card();
