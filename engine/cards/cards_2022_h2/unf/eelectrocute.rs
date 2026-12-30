// Generated from the card store by `just card header`: notes go below the end marker.
//! Eelectrocute {1}{R}
//! Instant
//!
//! Eelectrocute deals 2 damage to any target.
//! You may cast this card from your graveyard as long as you've rolled a 6 this turn. If you cast
//! it this way and it would be put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've rolled a 6 this turn", on a die with any number of faces.
const ROLLED_A_SIX: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::RolledValue(6), Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::Eelectrocute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .casting(&[CastingOption::FromGraveyardExiled {
        only_if: &ROLLED_A_SIX,
    }])
    .card();
