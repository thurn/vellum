// Generated from the card store by `just card header`: notes go below the end marker.
//! Otepec Huntmaster {1}{R}
//! Creature — Human Shaman, 1/2
//!
//! Dinosaur spells you cast cost {1} less to cast.
//! {T}: Target Dinosaur gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 41dfcbca2195, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OtepecHuntmaster
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Dinosaur),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Dinosaur),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
