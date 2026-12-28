// Generated from the card store by `just card header`: notes go below the end marker.
//! Akuta, Born of Ash {2}{B}{B}
//! Legendary Creature — Spirit, 3/2
//!
//! Haste
//! At the beginning of your upkeep, if you have more cards in hand than each opponent, you may
//! sacrifice a Swamp. If you do, return Akuta from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you have more cards in hand than each opponent".
const MORE: Condition = Condition::Compare(
    Amount::Count(&hand_of(&Players::You)),
    Comparison::MoreThan,
    Amount::Most(
        Players::EachOpponent,
        &Amount::Count(&hand_of(&Players::You)),
    ),
);

pub static CARD: CardDef = Printed::AkutaBornOfAsh
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&MORE)
            .effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(you(), Filter::Subtype(Subtype::Swamp), 1),
                ),
                if_then(if_you_do(), &return_to_battlefield(this())),
            ])),
    ])
    .card();
