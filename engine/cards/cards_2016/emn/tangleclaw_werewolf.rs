// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangleclaw Werewolf {2}{G}{G}
//! Creature — Werewolf Horror, 2/4
//!
//! This creature can block an additional creature each combat.
//! {6}{G}: Transform this creature.
//!
//! Fibrous Entangler
//! Creature — Eldrazi Werewolf, 4/6
//!
//! Vigilance
//! This creature must be blocked if able.
//! This creature can block an additional creature each combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TangleclawWerewolf,
    PrintedShape::TangleclawWerewolf,
    &[
        Printed::TangleclawWerewolf.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::BlockAdditional(Objects::This, 1),
                when: When::AsUsual,
            }),
            Ability::activated(Cost::mana(mana("{6}{G}"))).effect(&transform(this())),
        ]),
        Printed::FibrousEntangler
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::MustBeBlocked(Objects::This),
                    when: When::AsUsual,
                }),
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::BlockAdditional(Objects::This, 1),
                    when: When::AsUsual,
                }),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
