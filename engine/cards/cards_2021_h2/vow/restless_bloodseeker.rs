// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Bloodseeker {1}{B}
//! Creature — Vampire, 1/3
//!
//! At the beginning of your end step, if you gained life this turn, create a Blood token. (It's an
//! artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! Sacrifice two Blood tokens: Transform this creature. Activate only as a sorcery.
//!
//! Bloodsoaked Reveler
//! Creature — Vampire, 3/3
//!
//! At the beginning of your end step, if you gained life this turn, create a Blood token. (It's an
//! artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! {4}{B}: Each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread a74511ad7418, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = card_with_shape(
    Card::RestlessBloodseeker,
    PrintedShape::RestlessBloodseeker,
    &[
        Printed::RestlessBloodseeker.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ))
                .effect(&create_tokens(you(), &BLOOD, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
                Filter::All(&[Filter::Subtype(Subtype::Blood), Filter::Token]),
                2,
            )]))
            .as_a_sorcery()
            .effect(&transform(this())),
        ]),
        Printed::BloodsoakedReveler.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ))
                .effect(&create_tokens(you(), &BLOOD, 1)),
            Ability::activated(Cost::mana(mana("{4}{B}"))).effect(&sequence(&[
                lose_life(each_opponent(), 2),
                gain_life(you(), 2),
            ])),
        ]),
    ],
)
.creating(&[&BLOOD]);
