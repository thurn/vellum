// Generated from the card store by `just card header`: notes go below the end marker.
//! Brainspoil {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature that isn't enchanted. It can't be regenerated.
//! Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brainspoil
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Enchanted { ours: false }),
            ])))
            .effect(&destroy_without_regeneration(target())),
        Ability::transmute(mana("{1}{B}{B}")),
    ])
    .card();
