// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of Whiteclay {1}{W}{W}
//! Creature — Kithkin Cleric, 1/4
//!
//! {1}{W}{W}, {Q}: Return target creature card with mana value 3 or less from your graveyard to the
//! battlefield. ({Q} is the untap symbol.)
// End of the generated card header.
// Provisional (unread fe58747fa3ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrderOfWhiteclay
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}{W}"), &[CostPart::UNTAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
