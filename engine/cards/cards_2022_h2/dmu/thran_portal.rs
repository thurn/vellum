// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Portal
//! Land — Gate
//!
//! This land enters tapped unless you control two or fewer other lands.
//! As this land enters, choose a basic land type.
//! This land is the chosen type in addition to its other types.
//! Mana abilities of this land cost an additional 1 life to activate.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThranPortal
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_few_lands(2)),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::BasicLandType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::BasicLandType,
                set: false,
            }],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ManaAbilitiesCostLife {
                of: Objects::This,
                life: 1,
            },
            when: When::AsUsual,
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
