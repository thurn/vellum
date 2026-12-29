// Generated from the card store by `just card header`: notes go below the end marker.
//! Tsabo's Web {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! Each land with an activated ability that isn't a mana ability doesn't untap during its
//! controller's untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TsabosWeb
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::HasNonManaActivatedAbility,
            ]))),
            when: When::Never,
        }),
    ])
    .card();
