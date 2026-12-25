// Generated from the card store by `just card header`: notes go below the end marker.
//! Spite of Mogis {R}
//! Sorcery
//!
//! Spite of Mogis deals damage to target creature equal to the number of instant and sorcery cards
//! in your graveyard. Scry 1. (Look at the top card of your library. You may put that card on the
//! bottom.)
// End of the generated card header.
// Provisional (unread 4b8234ec3e6e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiteOfMogis
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
            },
            scry(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
