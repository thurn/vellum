// Generated from the card store by `just card header`: notes go below the end marker.
//! Ominous Seas {1}{U}
//! Enchantment
//!
//! Whenever you draw a card, put a foreshadow counter on this enchantment.
//! Remove eight foreshadow counters from this enchantment: Create an 8/8 blue Kraken creature
//! token.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 3e7d244c5503, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ominous Seas
static KRAKEN: CardDef = Token::KrakenToken.card();

pub static CARD: CardDef = Printed::OminousSeas
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            this(),
            CounterKind::Foreshadow,
            1,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::Foreshadow,
            8,
        )]))
        .effect(&create_tokens(you(), &KRAKEN, 1)),
        Ability::cycling(mana("{2}")),
    ])
    .card()
    .creating(&[&KRAKEN]);
