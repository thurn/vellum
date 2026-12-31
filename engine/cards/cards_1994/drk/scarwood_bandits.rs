// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarwood Bandits {2}{G}{G}
//! Creature — Human Rogue, 2/2
//!
//! Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
//! {2}{G}, {T}: Unless an opponent pays {2}, gain control of target artifact for as long as this
//! creature remains on the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarwoodBandits
    .keywords(Keywords::FORESTWALK)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
            .effect(&unless_any(
                &modify(
                    target(),
                    &[Modification::Control],
                    Duration::WhileSource(SourceBound::REMAINS),
                ),
                Players::EachOpponent,
                Cost::mana(mana("{2}")),
            )),
    ])
    .card();
