// Generated from the card store by `just card header`: notes go below the end marker.
//! Princess Irulan Corrino {1}{W}{U}{B}
//! Legendary Creature — Human Noble Advisor, 3/3
//!
//! Whenever you draw your second card each turn, you gain 2 life.
//! Whenever an opponent draws their second card each turn, they lose 2 life.
//! {T}: You and target opponent each draw two cards.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrincessIrulanCorrino
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .effect(&gain_life(you(), 2)),
        Ability::triggered(&const { Trigger::draws_nth(Players::EachOpponent, 2) })
            .effect(&lose_life(that_player(), 2)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[draw(you(), 2), draw(target_player(), 2)])),
    ])
    .card();
