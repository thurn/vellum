// Generated from the card store by `just card header`: notes go below the end marker.
//! Immerwolf {1}{R}{G}
//! Creature — Wolf, 2/2
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Each other creature you control that's a Wolf or a Werewolf gets +1/+1.
//! Non-Human Werewolves you control can't transform.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Immerwolf
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature_you_control(),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Wolf),
                    Filter::Subtype(Subtype::Werewolf),
                ]),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Transform(permanents(Filter::All(&[
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Subtype(Subtype::Werewolf),
                Filter::Whose(&Players::You),
            ]))),
            when: When::Never,
        }),
    ])
    .card();
