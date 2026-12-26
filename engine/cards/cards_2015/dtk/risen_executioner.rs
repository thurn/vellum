// Generated from the card store by `just card header`: notes go below the end marker.
//! Risen Executioner {2}{B}{B}
//! Creature — Zombie Warrior, 4/3
//!
//! This creature can't block.
//! Other Zombie creatures you control get +1/+1.
//! You may cast this creature from your graveyard if you pay {1} more to cast it for each other
//! creature card in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RisenExecutioner
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[CostPart::ManaForOthersInGraveyard(&Filter::Types(
            Types::CREATURE,
        ))],
        enters_with: None,
    }])
    .card();
