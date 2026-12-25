// Generated from the card store by `just card header`: notes go below the end marker.
//! Elenda, the Dusk Rose {2}{W}{B}
//! Legendary Creature — Vampire Knight, 1/1
//!
//! Lifelink
//! Whenever another creature dies, put a +1/+1 counter on Elenda.
//! When Elenda dies, create X 1/1 white Vampire creature tokens with lifelink, where X is Elenda's
//! power.
// End of the generated card header.
// Provisional (unread eea6b6377d04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elenda, the Dusk Rose
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::ElendaTheDuskRose
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &VAMPIRE,
                Amount::Power(Objects::This),
                Arrival::NONE,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&VAMPIRE]);
