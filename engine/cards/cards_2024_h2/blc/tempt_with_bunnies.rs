// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempt with Bunnies {2}{W}
//! Sorcery
//!
//! Tempting Offer — Draw a card and create a 1/1 white Rabbit creature token. Then each opponent
//! may draw a card and create a 1/1 white Rabbit creature token. For each opponent who does, you
//! draw a card and you create a 1/1 white Rabbit creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RABBIT: CardDef = Token::RabbitToken.card();

pub static CARD: CardDef = Printed::TemptWithBunnies
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 1),
        create_tokens(you(), &RABBIT, 1),
        offer_each(
            each_opponent(),
            &sequence(&[
                draw(that_player(), 1),
                create_tokens(that_player(), &RABBIT, 1),
            ]),
            &sequence(&[draw(you(), 1), create_tokens(you(), &RABBIT, 1)]),
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Tempting Offer")])
    .card()
    .creating(&[&RABBIT]);
