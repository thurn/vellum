// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania, Protector of Argoth {3}{G}{G}
//! Legendary Creature — Elemental, 5/3
//!
//! When Titania enters, return target land card from your graveyard to the battlefield.
//! Whenever a land you control is put into a graveyard from the battlefield, create a 5/3 green
//! Elemental creature token.
// End of the generated card header.
// Provisional (unread b394789cc9cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Titania, Protector of Argoth
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static ELEMENTAL: CardDef = Token::ElementalTokenG.card();

pub static CARD: CardDef = Printed::TitaniaProtectorOfArgoth
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &ELEMENTAL, 1)),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
