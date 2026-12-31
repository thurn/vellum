// Generated from the card store by `just card header`: notes go below the end marker.
//! Katabatic Winds {2}{G}
//! Enchantment
//!
//! Phasing (This phases in or out before you untap during each of your untap steps. While it's
//! phased out, it's treated as though it doesn't exist.)
//! Creatures with flying can't attack or block, and their activated abilities with {T} in their
//! costs can't be activated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KatabaticWinds
    .keywords(Keywords::PHASING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateTapAbilities(AbilitySources::Matching(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WINDS: &str = Card::KatabaticWinds;
    const ANGEL: &str = Card::SerraAngel;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it holds nothing on the turns it is phased out")
                .interaction(&[ANGEL])
                .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
                .battlefield(P1, &[ANGEL])
                .hand(P0, &[WINDS])
                .library(P0, &[ISLAND; 8])
                .library(P1, &[ISLAND; 8])
                .actions(&[
                    ME.casts(WINDS),
                    Resolve,
                    advance_to(3, TurnStep::Upkeep),
                    ME.controls(WINDS, 0),
                    advance_to(4, TurnStep::PrecombatMain),
                    THEM.plays(ISLAND),
                    THEM.attacks_with(ANGEL),
                    advance_to(4, TurnStep::EndOfCombat),
                    ME.life(16),
                ]),
        ];
}
