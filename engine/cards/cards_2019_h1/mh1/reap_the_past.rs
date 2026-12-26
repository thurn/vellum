// Generated from the card store by `just card header`: notes go below the end marker.
//! Reap the Past {X}{R}{G}
//! Sorcery
//!
//! Return X cards at random from your graveyard to your hand. Exile Reap the Past.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReapThePast
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_random_up_to(cards_in(Zone::Graveyard, &you(), Filter::Any), Amount::X),
        return_to_hand(those()),
        exile(this()),
    ]))])
    .card();
