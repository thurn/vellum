// Generated from the card store by `just card header`: notes go below the end marker.
//! Valentin, Dean of the Vein {B}
//! Legendary Creature — Vampire Warlock, 1/1
//!
//! Menace, lifelink
//! If a nontoken creature an opponent controls would die, exile it instead. When you do, you may
//! pay {2}. If you do, create a 1/1 black and green Pest creature token with "When this token dies,
//! you gain 1 life."
//!
//! Lisette, Dean of the Root {2}{G}{G}
//! Legendary Creature — Human Druid, 4/4
//!
//! Whenever you gain life, you may pay {1}. If you do, put a +1/+1 counter on each creature you
//! control and those creatures gain trample until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Valentin, Dean of the Vein // Lisette, Dean of the Root
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

const THEIR_NONTOKEN: Filter = Filter::All(&[
    creature(),
    nontoken(),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = card_with_shape(
    Card::ValentinDeanOfTheVein,
    PrintedShape::ValentinDeanOfTheVein,
    &[
        Printed::ValentinDeanOfTheVein
            .keywords(Keywords::MENACE.union(Keywords::LIFELINK))
            .abilities(&[
                Ability::replacing(&Replacement::exiles_dying(&THEIR_NONTOKEN))
                    .effect(&reflexive_always(1)),
                Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
                    may_pay(you(), mana("{2}")),
                    if_then(if_you_do(), &create_tokens(you(), &PEST, 1)),
                ])),
            ]),
        Printed::LisetteDeanOfTheRoot
            .abilities(&[Ability::triggered(&Trigger::gains_life(Players::You)).effect(
                &sequence(&[
                    may_pay(you(), mana("{1}")),
                    if_then(
                        if_you_do(),
                        &sequence(&[
                            add_counters(
                                permanents(Filter::All(&[creature(), yours()])),
                                CounterKind::PlusOne,
                                1,
                            ),
                            modify(
                                those(),
                                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                                Duration::EndOfTurn,
                            ),
                        ]),
                    ),
                ]),
            )]),
    ],
)
.creating(&[&PEST]);
