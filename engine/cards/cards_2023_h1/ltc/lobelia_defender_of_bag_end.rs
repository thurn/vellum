// Generated from the card store by `just card header`: notes go below the end marker.
//! Lobelia, Defender of Bag End {2}{B}
//! Legendary Creature — Halfling Citizen, 2/2
//!
//! When Lobelia enters, look at the top card of each opponent's library and exile those cards face
//! down.
//! {T}, Sacrifice an artifact: Choose one —
//! • Until end of turn, you may play a card exiled with Lobelia without paying its mana cost.
//! • Each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LobeliaDefenderOfBagEnd
    .abilities(&[
        when_enters(&sequence(&[
            look_at(you(), top_of_library(&Players::EachOpponent, 1)),
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinkedSeenBy {
                    cards: those(),
                    viewer: you(),
                },
            )),
        ])),
        Ability::activated_modal(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ]),
            &Modal::choose_one(&[
                Mode::new(
                    &permit_cast(
                        you(),
                        exiled_with_this(),
                        Duration::EndOfTurn,
                        CastTerms::FREE.played().once(),
                    ),
                    &[],
                ),
                Mode::new(
                    &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
                    &[],
                ),
            ]),
        ),
    ])
    .card();
