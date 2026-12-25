// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Vision {5}{R}{R}
//! Sorcery
//!
//! Return target instant or sorcery card from your graveyard to your hand. Volcanic Vision deals
//! damage equal to that card's mana value to each creature your opponents control. Exile Volcanic
//! Vision.
// End of the generated card header.
// Provisional (unread 789238f6702b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicVision
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                amount: Amount::ManaValue(target()),
            },
            exile(this()),
        ]))])
    .card();
