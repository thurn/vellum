// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Image {4}{G/U}{G/U}
//! Sorcery
//!
//! Create a token that's a copy of target creature.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (unread 387e86844435, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingImage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&create_copy(you(), target()))])
    .casting(&[CastingOption::Retrace])
    .card();
