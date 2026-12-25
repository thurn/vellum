// Generated from the card store by `just card header`: notes go below the end marker.
//! Patrician Geist {2}{U}
//! Creature — Spirit Knight, 2/2
//!
//! Flying
//! Other Spirits you control get +1/+1.
//! Spells you cast from your graveyard cost {1} less to cast.
// End of the generated card header.
// Provisional (unread beda6fa32a1e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatricianGeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Spirit),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::InZone(Zone::Graveyard),
            SpellCost::Less(1),
        )),
    ])
    .card();
