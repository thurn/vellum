// Generated from the card store by `just card header`: notes go below the end marker.
//! Refreshing Rain {3}{G}
//! Instant
//!
//! If an opponent controls a Swamp and you control a Forest, you may cast this spell without paying
//! its mana cost.
//! Target player gains 6 life.
// End of the generated card header.
// Provisional (unread be2889d39ede, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RefreshingRain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&gain_life(target_player(), 6))])
    .casting(&[CastingOption::alternative_if(
        &Condition::All(&[
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]),
        ManaCost::NONE,
        &[],
    )])
    .card();
