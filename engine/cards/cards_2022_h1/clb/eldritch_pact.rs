// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldritch Pact {6}{B}
//! Sorcery
//!
//! Target player draws X cards and loses X life, where X is the number of cards in their graveyard.
// End of the generated card header.
// Provisional (unread 59e35f54b4b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EldritchPact
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Draw {
                player: target_player(),
                count: Amount::Count(&graveyard_of(&target_player())),
            },
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Count(&graveyard_of(&target_player())),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
