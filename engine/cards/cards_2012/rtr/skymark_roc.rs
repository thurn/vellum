// Generated from the card store by `just card header`: notes go below the end marker.
//! Skymark Roc {2}{W}{U}
//! Creature — Bird, 3/3
//!
//! Flying
//! Whenever this creature attacks, you may return target creature defending player controls with
//! toughness 2 or less to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkymarkRoc
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), toughness_at_most(2)]),
            )
            .that_player_controls(),
        )
        .effect(&may(you(), &return_to_hand(target())))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
