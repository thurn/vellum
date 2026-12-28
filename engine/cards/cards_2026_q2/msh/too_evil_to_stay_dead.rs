// Generated from the card store by `just card header`: notes go below the end marker.
//! Too Evil to Stay Dead {2}{B}
//! Sorcery
//!
//! Teamwork 4 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 4 or more.)
//! Choose target creature card in your graveyard with mana value 4 or less. If this spell was cast
//! using teamwork, instead choose target creature card in your graveyard. Return the chosen card to
//! the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TooEvilToStayDead
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                mana_value_at_most(4),
                yours(),
            ]))
            .unless_paid(CastingKind::Teamwork),
            TargetSpec::graveyard_card(Filter::All(&[creature(), yours()]))
                .if_paid(CastingKind::Teamwork),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Teamwork),
            &return_to_battlefield(nth_target(1)),
            &return_to_battlefield(target()),
        ))])
    .casting(&[CastingOption::Teamwork(4)])
    .card();
