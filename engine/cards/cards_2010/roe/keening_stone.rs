// Generated from the card store by `just card header`: notes go below the end marker.
//! Keening Stone {6}
//! Artifact
//!
//! {5}, {T}: Target player mills X cards, where X is the number of cards in that player's
//! graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeningStone
    .abilities(
        &[Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .where_x()
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Count(&graveyard_of(&target_player())),
            })],
    )
    .card();
