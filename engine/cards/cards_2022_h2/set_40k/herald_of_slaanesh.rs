// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Slaanesh {2}{R}
//! Creature — Demon, 2/2
//!
//! Locus of Slaanesh — Demon spells you cast cost {2} less to cast.
//! Other Demons you control have haste.
// End of the generated card header.
// Provisional (unread 3690dbb3216b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfSlaanesh
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Demon),
            SpellCost::Less(2),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Demon),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Locus of Slaanesh")])
    .card();
