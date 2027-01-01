// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonfire {X}{R}
//! Sorcery
//!
//! Demonfire deals X damage to any target. If a creature dealt damage this way would die this turn,
//! exile it instead.
//! Hellbent — If you have no cards in hand, this spell can't be countered and the damage can't be
//! prevented.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const NO_CARDS: Condition = Condition::Compare(
    Amount::Count(&hand_of(&Players::You)),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::Demonfire
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                if_else(
                    NO_CARDS,
                    &Effect::Damage(DamageInstruction::DealDamageUnpreventable {
                        to: Recipients::target(SpecIx::new(0)),
                        amount: Amount::X,
                    }),
                    &Effect::DealDamage {
                        to: Recipients::target(SpecIx::new(0)),
                        amount: Amount::X,
                    },
                ),
                exile_instead_if_dies_this_turn(Objects::Matching(&Objects::Those, creature())),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        })
        .only_if(&NO_CARDS),
    ])
    .flavor_words(&[FlavorWord::new(1, "Hellbent")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
