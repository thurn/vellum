// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightwhorl Hermit {2}{U}
//! Creature — Rat Rogue, 1/4
//!
//! Vigilance
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+0
//! and can't be blocked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);
pub static CARD: CardDef = Printed::NightwhorlHermit
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(THRESHOLD),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&THRESHOLD),
    ])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
