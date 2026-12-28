// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrounge {2}{B}
//! Sorcery
//!
//! Target opponent chooses an artifact card in their graveyard. Put that card onto the battlefield
//! under your control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scrounge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                cards_in(
                    Zone::Graveyard,
                    &target_player(),
                    Filter::Types(Types::ARTIFACT),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ]))])
    .card();
