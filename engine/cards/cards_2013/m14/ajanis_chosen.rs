// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Chosen {2}{W}{W}
//! Creature — Cat Soldier, 3/3
//!
//! Whenever an enchantment you control enters, create a 2/2 white Cat creature token. If that
//! enchantment is an Aura, you may attach it to the token.
// End of the generated card header.
// Provisional (unread fd0cea116d94, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ajani's Chosen
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);
static CAT: CardDef = Token::CatToken.card();

pub static CARD: CardDef = Printed::AjanisChosen
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        create_tokens(you(), &CAT, 1),
        if_then(
            Condition::Is(Objects::TriggeredOn, Filter::Subtype(Subtype::Aura)),
            &may(you(), &attach(Objects::TriggeredOn, those())),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Enchantment)),
        (1, Reference::It),
        (2, Reference::The(ReferenceNoun::Token)),
    ])])
    .card()
    .creating(&[&CAT]);
