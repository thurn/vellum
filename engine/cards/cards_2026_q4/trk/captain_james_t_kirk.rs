// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain James T. Kirk {2}{R}
//! Legendary Creature — Human Officer, 2/2
//!
//! Whenever Captain Kirk enters or attacks, choose one. If you have no cards in hand, choose one or
//! more instead.
//! • Discard a card, then draw a card.
//! • Create a 1/1 red Officer creature token.
//! • Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::CaptainJamesTKirk
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS)).choosing(
            &Modal::choose_one(&[
                Mode::new(&sequence(&[discard(you(), 1), draw(you(), 1)]), &[]),
                Mode::new(&create_tokens(you(), &OFFICER, 1), &[]),
                Mode::new(
                    &modify(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                        &[Modification::ModifyPt(1, 0)],
                        Duration::EndOfTurn,
                    ),
                    &[],
                ),
            ])
            .with_extra(&ExtraModes {
                condition: Condition::Compare(
                    Amount::Count(&hand_of(&Players::You)),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                max: 3,
                optional: true,
            }),
        ),
    ])
    .card()
    .creating(&[&OFFICER]);
