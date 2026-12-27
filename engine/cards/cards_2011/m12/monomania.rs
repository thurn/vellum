// Generated from the card store by `just card header`: notes go below the end marker.
//! Monomania {3}{B}{B}
//! Sorcery
//!
//! Target player chooses a card in their hand and discards the rest.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REST: Filter = Filter::Not(&Filter::OneOf(&Objects::Those));

pub static CARD: CardDef = Printed::Monomania
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_cards_among(target_player(), hand_of(&target_player()), 1),
            discard_cards(cards_in(Zone::Hand, &const { target_player() }, REST)),
        ]))])
    .card();
