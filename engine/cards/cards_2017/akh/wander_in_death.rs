// Generated from the card store by `just card header`: notes go below the end marker.
//! Wander in Death {2}{B}
//! Sorcery
//!
//! Return up to two target creature cards from your graveyard to your hand.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 9869753247da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderInDeath
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
