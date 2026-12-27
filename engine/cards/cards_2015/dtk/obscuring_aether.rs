// Generated from the card store by `just card header`: notes go below the end marker.
//! Obscuring Aether {G}
//! Enchantment
//!
//! Face-down creature spells you cast cost {1} less to cast.
//! {1}{G}: Turn this enchantment face down. (It becomes a 2/2 creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObscuringAether
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[Filter::FaceDown, Filter::Types(Types::CREATURE)]),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&Effect::TurnFaceDown(this())),
    ])
    .card();
