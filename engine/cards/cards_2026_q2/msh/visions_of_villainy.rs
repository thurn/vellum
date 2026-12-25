// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Villainy {2}{B}
//! Instant
//!
//! This spell costs {1} less to cast if you control a Villain.
//! You draw two cards and lose 2 life.
// End of the generated card header.
// Provisional (unread 8ae60931312f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisionsOfVillainy
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Villain),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[draw(you(), 2), lose_life(you(), 2)])),
    ])
    .card();
