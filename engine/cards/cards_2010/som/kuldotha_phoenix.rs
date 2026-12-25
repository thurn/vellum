// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuldotha Phoenix {2}{R}{R}{R}
//! Creature — Phoenix, 4/4
//!
//! Flying, haste
//! Metalcraft — {4}: Return this card from your graveyard to the battlefield. Activate only during
//! your upkeep and only if you control three or more artifacts.
// End of the generated card header.
// Provisional (unread 562ec0f5e8e4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KuldothaPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::activated(Cost::mana(mana("{4}")))
        .only_if(&Condition::All(&[
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            },
        ]))
        .in_graveyard()
        .effect(&return_to_battlefield(this()))])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
