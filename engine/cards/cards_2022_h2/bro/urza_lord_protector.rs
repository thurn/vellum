// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza, Lord Protector {1}{W}{U}
//! Legendary Creature — Human Artificer, 2/4
//!
//! Artifact, instant, and sorcery spells you cast cost {1} less to cast.
//! {7}: If you both own and control Urza, Lord Protector and an artifact named The Mightstone and
//! Weakstone, exile them, then meld them into Urza, Planeswalker. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 83375f2af230, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::UrzaLordProtector,
    PrintedShape::UrzaLordProtector,
    &[Printed::UrzaLordProtector.abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::ARTIFACT.union(Types::INSTANT.union(Types::SORCERY))),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::mana(mana("{7}")))
            .as_a_sorcery()
            .effect(&if_then(
                own_and_control_meld_pair(Filter::Types(Types::ARTIFACT)),
                &meld(Filter::Types(Types::ARTIFACT)),
            )),
    ])],
);
