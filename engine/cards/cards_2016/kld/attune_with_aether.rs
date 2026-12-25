// Generated from the card store by `just card header`: notes go below the end marker.
//! Attune with Aether {G}
//! Sorcery
//!
//! Search your library for a basic land card, reveal it, put it into your hand, then shuffle. You
//! get {E}{E} (two energy counters).
// End of the generated card header.
// Provisional (unread 08a8c4077da2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AttuneWithAether
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        ),
        add_player_counters(you(), CounterKind::Energy, 2),
    ]))])
    .card();
