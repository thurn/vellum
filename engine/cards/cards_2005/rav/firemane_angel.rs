// Generated from the card store by `just card header`: notes go below the end marker.
//! Firemane Angel {3}{R}{W}{W}
//! Creature — Angel, 4/3
//!
//! Flying, first strike
//! At the beginning of your upkeep, if Firemane Angel is in your graveyard or on the battlefield,
//! you may gain 1 life.
//! {6}{R}{R}{W}{W}: Return this card from your graveyard to the battlefield. Activate only during
//! your upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiremaneAngel
    .keywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::OnBattlefield(this()))
            .effect(&may(you(), &gain_life(you(), 1))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&may(you(), &gain_life(you(), 1)))
            .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{6}{R}{R}{W}{W}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .in_graveyard()
            .effect(&return_to_battlefield(this())),
    ])
    .card();
