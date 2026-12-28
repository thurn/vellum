// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch of the Moors {3}{B}{B}
//! Creature — Human Warlock, 4/4
//!
//! Deathtouch
//! At the beginning of your end step, if you gained life this turn, each opponent sacrifices a
//! creature of their choice and you return up to one target creature card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GAINED_LIFE: Condition = Condition::GainedLifeThisTurn(Players::You);

pub static CARD: CardDef = Printed::WitchOfTheMoors
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&GAINED_LIFE)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                sacrifice_chosen(Players::EachOpponent, creature(), 1),
                return_to_hand(target()),
            ])),
    ])
    .card();
