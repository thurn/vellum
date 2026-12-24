// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of Forgotten Lore {2}{U}{U}
//! Creature — Sphinx, 3/3
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! Whenever this creature attacks, target instant or sorcery card in your graveyard gains flashback
//! until end of turn. The flashback cost is equal to that card's mana cost. (You may cast that card
//! from your graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfForgottenLore
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            instant_or_sorcery(),
            yours(),
        ])))
        .effect(&gain_flashback(target()))])
    .card();
