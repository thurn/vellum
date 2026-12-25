// Generated from the card store by `just card header`: notes go below the end marker.
//! Akoum Stonewaker {1}{R}
//! Creature — Human Shaman, 2/1
//!
//! Landfall — Whenever a land you control enters, you may pay {2}{R}. If you do, create a 3/1 red
//! Elemental creature token with trample and haste. Exile that token at the beginning of the next
//! end step.
// End of the generated card header.
// Provisional (unread 43dc16ce52d8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Akoum Stonewaker
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static ELEMENTAL: CardDef = Token::ElementalTokenR
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::AkoumStonewaker
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&sequence(&[
                may_pay(you(), mana("{2}{R}")),
                if_then(
                    if_you_do(),
                    &sequence(&[create_tokens(you(), &ELEMENTAL, 1), delay_with(1, those())]),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&ELEMENTAL]);
