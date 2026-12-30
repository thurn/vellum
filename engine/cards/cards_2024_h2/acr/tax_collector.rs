// Generated from the card store by `just card header`: notes go below the end marker.
//! Tax Collector {1}{W}
//! Creature — Human Advisor, 2/2
//!
//! When this creature enters, choose one —
//! • Tax — Until your next turn, spells your opponents cast cost {1} more to cast.
//! • Arrest — Detain target creature an opponent controls. (Until your next turn, that creature
//! can't attack or block and its activated abilities can't be activated.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    // Tax
    Mode::new(
        &change_rule(
            &RuleChange::spell_costs(Players::EachOpponent, Filter::Any, SpellCost::More(1)),
            Duration::UntilYourNextTurn,
        ),
        &[],
    )
    .costed(ManaCost::NONE, Some("Tax")),
    // Arrest
    Mode::new(
        &Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Detain(
            target(),
        ))),
        &[TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))],
    )
    .costed(ManaCost::NONE, Some("Arrest")),
]);

pub static CARD: CardDef = Printed::TaxCollector
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card();
