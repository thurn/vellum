// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnath, Locus of Mana {2}{G}
//! Legendary Creature — Elemental, 1/1
//!
//! You don't lose unspent green mana as steps and phases end.
//! Omnath gets +1/+1 for each unspent green mana you have.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREEN: Amount = Amount::UnspentManaOf(Players::You, ManaColor::Green);

pub static CARD: CardDef = Printed::OmnathLocusOfMana
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::keeps_unspent_mana(ManaColor::Green)),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&GREEN, &GREEN)],
        }),
    ])
    .card();
