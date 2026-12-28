// Generated from the card store by `just card header`: notes go below the end marker.
//! The Theorist, Jace Beleren {2}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 3
//!
//! At the beginning of each opponent's draw step, you draw a card.
//! +1: Create a 1/1 blue Illusion creature token.
//! −2: For each opponent, return up to one target artifact or creature that player controls to its
//! owner's hand.
//! −6: Draw three cards. Then put X +1/+1 counters on each creature you control, where X is the
//! number of cards in your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Theorist, Jace Beleren
static ILLUSION: CardDef = Token::IllusionTokenU.card();

pub static CARD: CardDef = Printed::TheTheoristJaceBeleren
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachOpponent))
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &ILLUSION, 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                )
                .for_each_opponent(),
            )
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::loyalty(-6))
            .where_x()
            .effect(&sequence(&[
                draw(you(), 3),
                Effect::AddCounters {
                    objects: permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    kind: CounterKind::PlusOne,
                    count: Amount::Count(&hand_of(&Players::You)),
                },
            ])),
    ])
    .wordings(&[
        Wording::of(0).says_you(),
        Wording::of(2).refers(&[(0, Reference::It)]),
        Wording::of(3).joined(&[Join::StopThen]),
    ])
    .card()
    .creating(&[&ILLUSION]);
