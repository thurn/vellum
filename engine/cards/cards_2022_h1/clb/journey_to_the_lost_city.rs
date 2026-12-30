// Generated from the card store by `just card header`: notes go below the end marker.
//! Journey to the Lost City {3}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, exile the top four cards of your library, then roll a d20.
//! 1—9 | You may put a land card from among those cards onto the battlefield.
//! 10—19 | Create a 2/2 green Wolf creature token, then put a +1/+1 counter on it for each creature
//! card among those cards.
//! 20 | Put all permanent cards exiled with this enchantment onto the battlefield, then sacrifice
//! it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::JourneyToTheLostCity
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile_linked(top_of_library(&Players::You, 4)),
            Effect::roll_d(
                20,
                &[
                    row(
                        1,
                        9,
                        &[
                            may_choose(
                                you(),
                                matching(&Objects::ExiledThisWay, land()),
                                Prompt::new(Purpose::Choose).most(1),
                            ),
                            put_onto_battlefield(&onto_battlefield(those())),
                        ],
                    ),
                    row(
                        10,
                        19,
                        &[
                            create_tokens(you(), &WOLF, 1),
                            Effect::AddCounters {
                                objects: those(),
                                kind: CounterKind::PlusOne,
                                count: Amount::Count(&matching(
                                    &Objects::ExiledThisWay,
                                    creature(),
                                )),
                            },
                        ],
                    ),
                    row(
                        20,
                        20,
                        &[
                            put_onto_battlefield(&onto_battlefield(matching(
                                &Objects::ExiledWithThis,
                                Filter::Types(Types::PERMANENT),
                            ))),
                            sacrifice(this()),
                        ],
                    ),
                ],
            ),
        ])),
    ])
    .card()
    .creating(&[&WOLF]);
