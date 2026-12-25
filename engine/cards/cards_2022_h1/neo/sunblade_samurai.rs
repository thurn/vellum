// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunblade Samurai {4}{W}
//! Enchantment Creature — Human Samurai, 4/4
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Channel — {2}, Discard this card: Search your library for a basic Plains card, reveal it, put it
//! into your hand, then shuffle. You gain 2 life.
// End of the generated card header.
// Provisional (unread e2599fe8aba1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunbladeSamurai
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::channel(mana("{2}")).effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        ),
        gain_life(you(), 2),
    ]))])
    .card();
