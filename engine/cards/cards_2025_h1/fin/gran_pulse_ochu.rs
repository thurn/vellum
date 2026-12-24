// Generated from the card store by `just card header`: notes go below the end marker.
//! Gran Pulse Ochu {G}
//! Creature — Plant Beast, 1/1
//!
//! Deathtouch
//! {8}: Until end of turn, this creature gets +1/+1 for each permanent card in your graveyard.
// End of the generated card header.
// Provisional (unread 22ecda56e92f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GranPulseOchu
    .keywords(Keywords::DEATHTOUCH)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{8}"))).effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )),
            )],
            Duration::EndOfTurn,
        ))],
    )
    .card();
