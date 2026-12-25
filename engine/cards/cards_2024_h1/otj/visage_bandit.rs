// Generated from the card store by `just card header`: notes go below the end marker.
//! Visage Bandit {3}{U}
//! Creature — Shapeshifter Rogue, 2/2
//!
//! You may have this creature enter as a copy of a creature you control, except it's a Shapeshifter
//! Rogue in addition to its other types.
//! Plot {2}{U} (You may pay {2}{U} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (unread 518806fd462d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisageBandit
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Some(ExceptIx::new(0)),
        )),
        Ability::plot(mana("{2}{U}")),
    ])
    .excepts(&[CopyException(&[
        CopyChange::AddSubtype(Subtype::Shapeshifter),
        CopyChange::AddSubtype(Subtype::Rogue),
    ])])
    .card();
