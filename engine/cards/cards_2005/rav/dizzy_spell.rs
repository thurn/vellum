// Generated from the card store by `just card header`: notes go below the end marker.
//! Dizzy Spell {U}
//! Instant
//!
//! Target creature gets -3/-0 until end of turn.
//! Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DizzySpell
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::EndOfTurn,
            )),
        Ability::transmute(mana("{1}{U}{U}")),
    ])
    .card();
