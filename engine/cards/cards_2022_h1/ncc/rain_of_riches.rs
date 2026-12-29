// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Riches {3}{R}{R}
//! Enchantment
//!
//! When this enchantment enters, create two Treasure tokens.
//! The first spell you cast each turn that mana from a Treasure was spent to cast has cascade.
//! (When you cast the spell, exile cards from the top of your library until you exile a nonland
//! card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the
//! bottom in a random order.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "The first spell you cast each turn that mana from a Treasure was spent to cast".
const FIRST_TREASURE_SPELL: Filter = Filter::All(&[
    Filter::SpellCastOrdinalThisTurn(CastNumber::ByCasterPaidFrom(1, Subtype::Treasure)),
    yours(),
    Filter::InZone(Zone::Stack),
]);

pub static CARD: CardDef = Printed::RainOfRiches
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(FIRST_TREASURE_SPELL),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
    ])
    .grants(&[Ability::cascade()])
    .card()
    .creating(&[&TREASURE]);
