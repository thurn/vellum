// Generated from the card store by `just card header`: notes go below the end marker.
//! Pull from the Deep {2}{U}{U}
//! Sorcery
//!
//! Return up to one target instant card and up to one target sorcery card from your graveyard to
//! your hand. Exile Pull from the Deep.
// End of the generated card header.
// Provisional (unread 8a82ed02eff3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PullFromTheDeep
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(Objects::And(&target(), &nth_target(1))),
            exile(this()),
        ]))])
    .card();
