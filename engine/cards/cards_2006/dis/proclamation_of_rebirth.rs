// Generated from the card store by `just card header`: notes go below the end marker.
//! Proclamation of Rebirth {2}{W}
//! Sorcery
//!
//! Return up to three target creature cards with mana value 1 or less from your graveyard to the
//! battlefield.
//! Forecast — {5}{W}, Reveal this card from your hand: Return target creature card with mana value
//! 1 or less from your graveyard to the battlefield. (Activate only during your upkeep and only
//! once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    mana_value_at_most(1),
]);

pub static CARD: CardDef = Printed::ProclamationOfRebirth
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                3,
                TargetKind::GraveyardCard,
                SMALL_CREATURE,
            ))
            .effect(&return_to_battlefield(target())),
        Ability::forecast(
            mana("{5}{W}"),
            &TargetSpec::one(TargetKind::GraveyardCard, SMALL_CREATURE),
            &return_to_battlefield(target()),
        ),
    ])
    .card();
