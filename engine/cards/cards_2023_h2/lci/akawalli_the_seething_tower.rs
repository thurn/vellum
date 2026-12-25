// Generated from the card store by `just card header`: notes go below the end marker.
//! Akawalli, the Seething Tower {1}{B}{G}
//! Legendary Creature — Fungus, 3/3
//!
//! Descend 4 — As long as there are four or more permanent cards in your graveyard, Akawalli gets
//! +2/+2 and has trample.
//! Descend 8 — As long as there are eight or more permanent cards in your graveyard, Akawalli gets
//! an additional +2/+2 and can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR: Condition = Condition::Compare(
    Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::PERMANENT),
    )),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

const EIGHT: Condition = Condition::Compare(
    Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::PERMANENT),
    )),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::AkawalliTheSeethingTower
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(FOUR),
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(EIGHT),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))).only_if(&EIGHT),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Descend 4"),
        FlavorWord::new(1, "Descend 8"),
    ])
    .card();
