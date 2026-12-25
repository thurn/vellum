// Generated from the card store by `just card header`: notes go below the end marker.
//! Bond of Revival {4}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield. It gains haste until your
//! next turn.
// End of the generated card header.
// Provisional (unread 9b939f9da790, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondOfRevival
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::UntilYourNextTurn,
            ),
        ]))])
    .card();
