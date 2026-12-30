// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin Danse, Steel Maverick {2}{W}
//! Legendary Artifact Creature — Synth Knight, 3/3
//!
//! Vigilance, lifelink
//! Exile Paladin Danse: Each creature you control that's an artifact or Human gains indestructible
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaladinDanseSteelMaverick
    .keywords(Keywords::LIFELINK.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::Exile)])).effect(&modify(
            permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Subtype(Subtype::Human),
                ]),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).says_each()])
    .card();
