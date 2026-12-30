// Generated from the card store by `just card header`: notes go below the end marker.
//! Stirring Bard {3}{R}
//! Creature — Dragon Bard, 0/4
//!
//! Defender
//! When this creature enters, you take the initiative.
//! Mantle of Inspiration — {T}: Target creature gains menace and haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StirringBard
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you())),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::MENACE.union(Keywords::HASTE),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Mantle of Inspiration")])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
