// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Omens {4}{B}
//! Sorcery
//!
//! Converge — Target player discards X cards, where X is the number of colors of mana spent to cast
//! this spell.
// End of the generated card header.
// Provisional (unread 167675859804, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneOmens
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&Effect::Discard {
            player: target_player(),
            count: Amount::ColorsSpent,
        })])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
