// Generated from the card store by `just card header`: notes go below the end marker.
//! Duplicity {3}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, exile the top five cards of your library face down.
//! At the beginning of your upkeep, you may exile all cards from your hand face down. If you do,
//! put all other cards you own exiled with this enchantment into your hand.
//! At the beginning of your end step, discard a card.
//! When you lose control of this enchantment, put all cards exiled with this enchantment into their
//! owner's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Duplicity
    .abilities(&[
        when_enters(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownLinked(top_of_library(&you(), 5)),
        ))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &sequence(&[
                Effect::Keyword(&KeywordEffect::FaceDown(
                    FaceDownEffect::ExileFaceDownLinked(hand_of(&Players::You)),
                )),
                return_to_hand(matching(
                    &exiled_with_this(),
                    Filter::All(&[
                        Filter::Owned(&Players::You),
                        Filter::Not(&Filter::OneOf(&those())),
                    ]),
                )),
            ]),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&discard(you(), 1)),
        Ability::triggered(&Trigger::LOSES_CONTROL).effect(&put_into_graveyard(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DUPLICITY: &str = Card::Duplicity;

    pub const SCENARIOS: &[Scenario] = &[
        // The cards are linked to it as it enters, and leave exile as it does.
        Scenario::new("the five cards Duplicity exiles go to the graveyard with it")
            .interaction(&[Card::Disenchant])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[DUPLICITY, Card::Disenchant])
            .library(P0, &[Card::Forest; 6])
            .actions(&[
                ME.casts(DUPLICITY),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Exile, 5),
                ME.casts(Card::Disenchant),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Card::Forest, 5),
            ]),
        // The player who lost control has the ability, and it triggers once.
        Scenario::new("another player gaining control empties Duplicity's exile")
            .interaction(&[Card::Confiscate])
            .battlefield(P0, &[Card::Island; 5])
            .battlefield(P1, &[Card::Island; 6])
            .hand(P0, &[DUPLICITY])
            .hand(P1, &[Card::Confiscate])
            .library(P0, &[Card::Forest; 6])
            .actions(&[
                ME.casts(DUPLICITY),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::Confiscate),
                THEM.targets(DUPLICITY),
                Resolve,
                THEM.controls(DUPLICITY, 1),
                stack(1),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, Card::Forest, 5),
            ]),
    ];
}
