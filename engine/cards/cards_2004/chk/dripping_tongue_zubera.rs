// Generated from the card store by `just card header`: notes go below the end marker.
//! Dripping-Tongue Zubera {1}{G}
//! Creature — Zubera Spirit, 1/2
//!
//! When this creature dies, create a 1/1 colorless Spirit creature token for each Zubera that died
//! this turn.
// End of the generated card header.
// Provisional (unread 3c54da0edf2c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dripping-Tongue Zubera
static SPIRIT: CardDef = Token::SpiritToken.card();

pub static CARD: CardDef = Printed::DrippingTongueZubera
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &SPIRIT,
            Amount::Tally(
                Players::EachPlayer,
                Tally::ZoneMoves(ZoneMoves::died(&Filter::Subtype(Subtype::Zubera))),
                Span::ThisTurn,
            ),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&SPIRIT]);
