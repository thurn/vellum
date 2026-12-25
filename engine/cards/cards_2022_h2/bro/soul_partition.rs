// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Partition {1}{W}
//! Instant
//!
//! Exile target nonland permanent. For as long as that card remains exiled, its owner may play it.
//! A spell cast by an opponent this way costs {2} more to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulPartition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))
        .effect(&sequence(&[
            exile(target()),
            if_else(
                Condition::Is(those(), Filter::Owned(&Players::You)),
                &permit_cast(
                    you(),
                    those(),
                    Duration::Indefinite,
                    CastTerms::PLAIN.played(),
                ),
                &permit_cast(
                    owner_of(those()),
                    those(),
                    Duration::Indefinite,
                    CastTerms::PLAIN.costing_more(2).played(),
                ),
            ),
        ]))])
    .card();
