// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Council of Orzhova {W}{W}{B}{B}
//! Legendary Creature — Spirit, 4/4
//!
//! When Ghost Council of Orzhova enters, target opponent loses 1 life and you gain 1 life.
//! {1}, Sacrifice a creature: Exile Ghost Council of Orzhova. Return it to the battlefield under
//! its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread fd7595f61d0b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostCouncilOfOrzhova
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ])),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .effect(&sequence(&[exile(this()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
