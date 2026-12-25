// Generated from the card store by `just card header`: notes go below the end marker.
//! Baithook Angler {1}{U}
//! Creature — Human Peasant, 2/1
//!
//! Disturb {1}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Hook-Haunt Drifter
//! Creature — Spirit, 1/2
//!
//! Flying
//! If Hook-Haunt Drifter would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (unread 2e98193bbc54, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BaithookAngler,
    PrintedShape::BaithookAngler,
    &[
        Printed::BaithookAngler.casting(&[CastingOption::Disturb(mana("{1}{U}"))]),
        Printed::HookHauntDrifter
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::replacing(&Replacement::put_into(
                &Filter::Named("Hook-Haunt Drifter"),
                Zone::Graveyard,
                Zone::Exile,
            ))]),
    ],
);
