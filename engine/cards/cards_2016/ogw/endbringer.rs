// Generated from the card store by `just card header`: notes go below the end marker.
//! Endbringer {5}{C}
//! Creature — Eldrazi, 5/5
//!
//! Untap this creature during each other player's untap step.
//! {T}: This creature deals 1 damage to any target.
//! {C}, {T}: Target creature can't attack or block this turn.
//! {C}{C}, {T}: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: Objects::This,
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Endbringer
    .abilities(&[
        Ability::rule_change(&UNTAPS),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::of(mana("{C}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Attack(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::of(mana("{C}{C}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
