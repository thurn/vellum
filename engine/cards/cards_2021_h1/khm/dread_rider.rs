// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Rider {5}{B}
//! Creature — Spirit Knight, 3/7
//!
//! {1}{B}, {T}, Exile a creature card from your graveyard: Target opponent loses 3 life.
// End of the generated card header.
// Provisional (unread 4ad39452f9b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadRider
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[
            CostPart::TAP,
            CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
        ],
    ))
    .target(&TargetSpec::opponent())
    .effect(&lose_life(target_player(), 3))])
    .card();
