// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandwurm Convergence {6}{G}{G}
//! Enchantment
//!
//! Creatures with flying can't attack you or planeswalkers you control.
//! At the beginning of your end step, create a 5/5 green Wurm creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sandwurm Convergence
static WURM: CardDef = Token::WurmToken.card();

pub static CARD: CardDef = Printed::SandwurmConvergence
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYouOrYourPlaneswalkers(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            }),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
            you(),
            &WURM,
            1,
        )),
    ])
    .card()
    .creating(&[&WURM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
