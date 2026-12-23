// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Rider {5}{B}
//! Creature — Spirit Knight, 3/7
//!
//! {1}{B}, {T}, Exile a creature card from your graveyard: Target opponent loses 3 life.
// End of the generated card header.
// Phase draft 4ad39452f9b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
