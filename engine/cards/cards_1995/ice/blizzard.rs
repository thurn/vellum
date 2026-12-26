// Generated from the card store by `just card header`: notes go below the end marker.
//! Blizzard {G}{G}
//! Enchantment
//!
//! Cast this spell only if you control a snow land.
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Creatures with flying don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread c5bb697a38e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blizzard
    .cast_only_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Battlefield),
            Filter::Supertypes(Supertypes::SNOW),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            when: When::Never,
        }),
    ])
    .card();
