// Generated from the card store by `just card header`: notes go below the end marker.
//! Resurgent Belief
//! Sorcery
//!
//! Suspend 2—{1}{W} (Rather than cast this card from your hand, pay {1}{W} and exile it with two
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost.)
//! Return all enchantment cards from your graveyard to the battlefield. (Auras with nothing to
//! enchant remain in your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResurgentBelief
    .abilities(&[
        Ability::suspend(2, mana("{1}{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell().effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Types(Types::ENCHANTMENT),
        ))),
    ])
    .card();
