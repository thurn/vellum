// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalwart Valkyrie {3}{W}
//! Creature — Angel Warrior, 3/2
//!
//! You may pay {1}{W} and exile a creature card from your graveyard rather than pay this spell's
//! mana cost.
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalwartValkyrie
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::alternative(
        mana("{1}{W}"),
        &[CostPart::exile(
            1,
            Zone::Graveyard,
            Filter::Types(Types::CREATURE),
        )],
    )])
    .card();
