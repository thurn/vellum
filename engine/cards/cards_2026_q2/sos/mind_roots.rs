// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Roots {1}{B}{G}
//! Sorcery
//!
//! Target player discards two cards. Put up to one land card discarded this way onto the
//! battlefield tapped under your control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindRoots
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 2),
            may_choose(
                you(),
                Objects::Matching(&Objects::Discarded, Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield_under(those(), Players::You)
            }),
        ]))])
    .card();
