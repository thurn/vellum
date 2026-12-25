// Generated from the card store by `just card header`: notes go below the end marker.
//! Resounding Scream {2}{B}
//! Sorcery
//!
//! Target player discards a card at random.
//! Cycling {5}{U}{B}{R} ({5}{U}{B}{R}, Discard this card: Draw a card.)
//! When you cycle this card, target player discards two cards at random.
// End of the generated card header.
// Provisional (unread b70186f9aad1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResoundingScream
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&discard_at_random(target_player(), Amount::Fixed(1))),
        Ability::cycling(mana("{5}{U}{B}{R}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::player())
            .effect(&discard_at_random(target_player(), Amount::Fixed(2))),
    ])
    .card();
