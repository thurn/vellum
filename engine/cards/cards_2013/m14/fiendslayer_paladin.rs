// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiendslayer Paladin {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! This creature can't be the target of black or red spells your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiendslayerPaladin
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantBeTargetedByOpponentsSpells {
            objects: Objects::This,
            spells: Filter::Colors(Colors::BLACK.union(Colors::RED)),
        },
        when: When::Never,
    })])
    .card();
