// Generated from the card store by `just card header`: notes go below the end marker.
//! Coffin Puppets {3}{B}{B}
//! Creature — Zombie, 3/3
//!
//! Sacrifice two lands: Return this card from your graveyard to the battlefield. Activate only
//! during your upkeep and only if you control a Swamp.
// End of the generated card header.
// Provisional (unread 4cd09fb38f9e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoffinPuppets
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
        Filter::Types(Types::LAND),
        2,
    )]))
    .only_if(&Condition::All(&[
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        },
    ]))
    .in_graveyard()
    .effect(&return_to_battlefield(this()))])
    .card();
