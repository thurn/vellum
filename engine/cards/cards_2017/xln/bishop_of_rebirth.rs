// Generated from the card store by `just card header`: notes go below the end marker.
//! Bishop of Rebirth {3}{W}{W}
//! Creature — Vampire Cleric, 3/4
//!
//! Vigilance
//! Whenever this creature attacks, you may return target creature card with mana value 3 or less
//! from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread b65319ad31db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BishopOfRebirth
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&may(you(), &return_to_battlefield(target())))])
    .card();
