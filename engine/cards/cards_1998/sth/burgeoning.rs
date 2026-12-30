// Generated from the card store by `just card header`: notes go below the end marker.
//! Burgeoning {G}
//! Enchantment
//!
//! Whenever an opponent plays a land, you may put a land card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::Burgeoning
    .abilities(&[Ability::triggered(
        &Trigger::of(TriggerEvent::PlaysLand, Subject::A(Filter::Any)).whose(Players::EachOpponent),
    )
    .effect(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
    ]))])
    .card();
