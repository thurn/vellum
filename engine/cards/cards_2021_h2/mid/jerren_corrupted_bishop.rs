// Generated from the card store by `just card header`: notes go below the end marker.
//! Jerren, Corrupted Bishop {2}{B}
//! Legendary Creature — Human Cleric, 2/3
//!
//! Whenever Jerren enters or another nontoken Human you control dies, you lose 1 life and create a
//! 1/1 white Human creature token.
//! {2}: Target Human you control gains lifelink until end of turn.
//! At the beginning of your end step, if you have exactly 13 life, you may pay {4}{B}{B}. If you
//! do, transform Jerren.
//!
//! Ormendahl, the Corrupter
//! Legendary Creature — Demon, 6/6
//!
//! Flying, trample, lifelink
//! Sacrifice another creature: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static HUMAN: CardDef = Token::HumanTokenW.card();

const HUMAN_YOU_CONTROL: Filter = Filter::All(&[Filter::Subtype(Subtype::Human), yours()]);

static ENTERS_OR_HUMAN_DIES: Trigger = Trigger::ENTERS.also(&Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Not(&Filter::Token),
        yours(),
    ])),
));

pub static CARD: CardDef = card_with_shape(
    Card::JerrenCorruptedBishop,
    PrintedShape::JerrenCorruptedBishop,
    &[
        Printed::JerrenCorruptedBishop.abilities(&[
            Ability::triggered(&ENTERS_OR_HUMAN_DIES).effect(&sequence(&[
                lose_life(you(), 1),
                create_tokens(you(), &HUMAN, 1),
            ])),
            Ability::activated(Cost::mana(mana("{2}")))
                .target(&TargetSpec::permanent(HUMAN_YOU_CONTROL))
                .effect(&modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                )),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::Equal,
                    Amount::Fixed(13),
                ))
                .effect(&sequence(&[
                    may_pay(you(), mana("{4}{B}{B}")),
                    if_then(if_you_do(), &transform(this())),
                ])),
        ]),
        Printed::OrmendahlTheCorrupter
            .keywords(
                Keywords::FLYING
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::LIFELINK),
            )
            .abilities(&[
                Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
                    Filter::Types(Types::CREATURE),
                )]))
                .effect(&draw(you(), 1)),
            ]),
    ],
)
.creating(&[&HUMAN]);
