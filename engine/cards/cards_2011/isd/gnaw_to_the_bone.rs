// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnaw to the Bone {2}{G}
//! Instant
//!
//! You gain 2 life for each creature card in your graveyard.
//! Flashback {2}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 7364b3ed07b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnawToTheBone
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
        ),
    })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{G}"),
        parts: &[],
    }])
    .card();
