// Generated from the card store by `just card header`: notes go below the end marker.
//! Pedantic Learning {U}{U}
//! Enchantment
//!
//! Whenever a land card is put into your graveyard from your library, you may pay {1}. If you do,
//! draw a card.
// End of the generated card header.
// Provisional (unread 6885ead625ed, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PedanticLearning
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Library),
                },
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
            .whose(Players::You)
        },
    )
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
