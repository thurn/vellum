// Generated from the card store by `just card header`: notes go below the end marker.
//! Otarian Juggernaut {4}
//! Artifact Creature — Juggernaut, 2/3
//!
//! This creature can't be blocked by Walls.
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +3/+0
//! and attacks each combat if able.
// End of the generated card header.
// Provisional (unread f634ea6759dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OtarianJuggernaut
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ))
        .in_paragraph_before(),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
