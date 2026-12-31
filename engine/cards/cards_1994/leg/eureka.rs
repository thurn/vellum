// Generated from the card store by `just card header`: notes go below the end marker.
//! Eureka {2}{G}{G}
//! Sorcery
//!
//! Starting with you, each player may put a permanent card from their hand onto the battlefield.
//! Repeat this process until no one puts a card onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EACH_PUTS_ONE: Effect = starting_with_you(
    each_player(),
    &sequence(&[
        may_choose_hidden(
            that_player(),
            cards_in(Zone::Hand, &that_player(), Filter::Types(Types::PERMANENT)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
    ]),
);

pub static CARD: CardDef = Printed::Eureka
    .abilities(&[Ability::spell().effect(&Effect::Repeat {
        player: Players::You,
        body: &EACH_PUTS_ONE,
        stop: Stop::Unless(&Condition::Did),
    })])
    .card();
