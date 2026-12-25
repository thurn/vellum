// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of the Ruins {5}{W}{W}
//! Artifact Creature — Angel, 5/7
//!
//! Flying
//! When this creature enters, exile up to two target artifacts and/or enchantments.
//! Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put
//! it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfTheRuins
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&exile(target())),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
    ])
    .card();
