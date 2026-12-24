// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayspeaker Bodyguard {3}{W}
//! Creature — Orc Monk, 3/4
//!
//! When this creature enters, return target nonland permanent card with mana value 2 or less from
//! your graveyard to your hand.
//! Flurry — Whenever you cast your second spell each turn, tap target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WayspeakerBodyguard
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(2),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&Effect::Tap(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Flurry")])
    .card();
