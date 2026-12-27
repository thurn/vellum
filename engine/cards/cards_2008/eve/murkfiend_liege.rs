// Generated from the card store by `just card header`: notes go below the end marker.
//! Murkfiend Liege {2}{G/U}{G/U}{G/U}
//! Creature — Horror, 4/4
//!
//! Other green creatures you control get +1/+1.
//! Other blue creatures you control get +1/+1.
//! Untap all green and/or blue creatures you control during each other player's untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: permanents(Filter::All(&[
            creature(),
            yours(),
            Filter::AnyOf(&[Filter::Colors(Colors::GREEN), Filter::Colors(Colors::BLUE)]),
        ])),
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MurkfiendLiege
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Colors(Colors::GREEN),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Colors(Colors::BLUE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&UNTAPS),
    ])
    .card();
