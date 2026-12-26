// Generated from the card store by `just card header`: notes go below the end marker.
//! An-Zerrin Ruins {2}{R}{R}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures of the chosen type don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread f75a2fc86759, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnZerrinRuins
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
            when: When::Never,
        }),
    ])
    .card();
