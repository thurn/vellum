// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil of the New Dawn {3}{W}
//! Enchantment
//!
//! Whenever a creature is put into your graveyard from the battlefield, you may pay {1}{W}. If you
//! do, return that card to your hand.
// End of the generated card header.
// Provisional (unread 550b4b337d41, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigilOfTheNewDawn
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::You)
        },
    )
    .effect(&sequence(&[
        may_pay(you(), mana("{1}{W}")),
        if_then(if_you_do(), &return_to_hand(that_card())),
    ]))])
    .card();
