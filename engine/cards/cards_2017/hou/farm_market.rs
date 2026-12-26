// Generated from the card store by `just card header`: notes go below the end marker.
//! Farm {2}{W}
//! Instant
//!
//! Destroy target attacking or blocking creature.
//!
//! Market {2}{U}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Draw two cards, then discard two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FarmMarket,
    PrintedShape::Farm,
    &[
        Printed::Farm.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&destroy(target()))]),
        Printed::Market
            .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 2)]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])])
            .casting(&[CastingOption::Aftermath]),
    ],
);
