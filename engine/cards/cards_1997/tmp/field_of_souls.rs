// Generated from the card store by `just card header`: notes go below the end marker.
//! Field of Souls {2}{W}{W}
//! Enchantment
//!
//! Whenever a nontoken creature is put into your graveyard from the battlefield, create a 1/1 white
//! Spirit creature token with flying.
// End of the generated card header.
// Provisional (unread 1cab76a96670, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Field of Souls
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
)
.whose(Players::You);
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FieldOfSouls
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
