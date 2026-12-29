// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Tentacles {1}{U}{B}
//! Sorcery
//!
//! Target opponent mills eight cards. You may put an artifact card from that player's graveyard
//! onto the battlefield under your control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspingTentacles
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            mill(target_player(), 8),
            may_choose(
                you(),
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
