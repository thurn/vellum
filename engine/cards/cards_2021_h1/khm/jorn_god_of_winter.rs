// Generated from the card store by `just card header`: notes go below the end marker.
//! Jorn, God of Winter {2}{G}
//! Legendary Snow Creature — God, 3/3
//!
//! Whenever Jorn attacks, untap each snow permanent you control.
//!
//! Kaldring, the Rimestaff {1}{U}{B}
//! Legendary Snow Artifact
//!
//! {T}: You may play target snow permanent card from your graveyard this turn. If you do, it enters
//! tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::JornGodOfWinter,
    PrintedShape::JornGodOfWinter,
    &[
        Printed::JornGodOfWinter.abilities(&[whenever_attacks(&Effect::Untap(permanents(
            Filter::All(&[
                Filter::Supertypes(Supertypes::SNOW),
                Filter::Whose(&Players::You),
            ]),
        )))]),
        Printed::KaldringTheRimestaff.abilities(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Supertypes(Supertypes::SNOW),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&permit_cast(
                you(),
                target(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().permanents_entering_tapped(),
            ))]),
    ],
);
