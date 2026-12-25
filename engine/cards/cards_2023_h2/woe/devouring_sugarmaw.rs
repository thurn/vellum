// Generated from the card store by `just card header`: notes go below the end marker.
//! Devouring Sugarmaw {2}{B}{B}
//! Creature — Horror, 6/6
//!
//! Menace, trample
//! At the beginning of your upkeep, you may sacrifice an artifact, enchantment, or token. If you
//! don't, tap this creature.
//!
//! Have for Dinner {1}{W}
//! Instant — Adventure
//!
//! Create a 1/1 white Human creature token and a Food token. (Then exile this card. You may cast
//! the creature later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::DevouringSugarmaw,
    PrintedShape::DevouringSugarmaw,
    &[
        Printed::DevouringSugarmaw
            .keywords(Keywords::MENACE.union(Keywords::TRAMPLE))
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &sequence(&[
                        may(
                            you(),
                            &sacrifice_chosen(
                                you(),
                                Filter::AnyOf(&[
                                    Filter::Types(Types::ARTIFACT),
                                    Filter::Types(Types::ENCHANTMENT),
                                    Filter::Token,
                                ]),
                                1,
                            ),
                        ),
                        if_then(Condition::Not(&Condition::Did), &Effect::Tap(this())),
                    ]),
                ),
            ]),
        Printed::HaveForDinner.abilities(&[Ability::spell().effect(&sequence(&[
            create_tokens(you(), &HUMAN, 1),
            create_tokens(you(), &FOOD, 1),
        ]))]),
    ],
)
.creating(&[&HUMAN, &FOOD]);
