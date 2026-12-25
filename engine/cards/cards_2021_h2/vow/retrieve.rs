// Generated from the card store by `just card header`: notes go below the end marker.
//! Retrieve {2}{G}
//! Sorcery
//!
//! Return up to one target creature card and up to one target noncreature permanent card from your
//! graveyard to your hand. Exile Retrieve.
// End of the generated card header.
// Provisional (unread e0260932bb3d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Retrieve
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(Objects::And(&target(), &nth_target(1))),
            exile(this()),
        ]))])
    .card();
