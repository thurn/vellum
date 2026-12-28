// Generated from the card store by `just card header`: notes go below the end marker.
//! Oversold Cemetery {1}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, if you have four or more creature cards in your graveyard, you
//! may return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OversoldCemetery
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
