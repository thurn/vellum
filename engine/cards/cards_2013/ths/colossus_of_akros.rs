// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossus of Akros {8}
//! Artifact Creature — Golem, 10/10
//!
//! Defender, indestructible
//! {10}: Monstrosity 10. (If this creature isn't monstrous, put ten +1/+1 counters on it and it
//! becomes monstrous.)
//! As long as this creature is monstrous, it has trample and can attack as though it didn't have
//! defender.
// End of the generated card header.
// Provisional (unread b5991ef21e1a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossusOfAkros
    .keywords(Keywords::DEFENDER.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{10}"))).effect(&monstrosity(10)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Monstrous(Objects::This)),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::rule_change(&attack_despite_defender(Objects::This))
            .only_if(&Condition::Monstrous(Objects::This))
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
