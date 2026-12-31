// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovikan Horror {3}{B}
//! Creature — Horror Spirit, 2/2
//!
//! At the beginning of the end step, if this card is in your graveyard with a creature card
//! directly above it, you may return this card to your hand.
//! {1}, Sacrifice a creature: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BURIED: Condition =
    Condition::CardDirectlyAboveInGraveyard(Objects::This, &Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::KrovikanHorror
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .in_graveyard()
            .only_if(&BURIED)
            .effect(&may(you(), &return_to_hand(this()))),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
