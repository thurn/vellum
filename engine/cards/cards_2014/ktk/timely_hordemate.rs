// Generated from the card store by `just card header`: notes go below the end marker.
//! Timely Hordemate {3}{W}
//! Creature — Human Warrior, 3/2
//!
//! Raid — When this creature enters, if you attacked this turn, return target creature card with
//! mana value 2 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread ad389a5211fc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimelyHordemate
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(2),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
