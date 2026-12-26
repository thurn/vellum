// Generated from the card store by `just card header`: notes go below the end marker.
//! Insult {2}{R}
//! Sorcery
//!
//! Damage can't be prevented this turn. If a source you control would deal damage this turn, it
//! deals double that damage instead.
//!
//! Injury {2}{R}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Injury deals 2 damage to target creature and 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static NO_PREVENTION: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PreventDamage { combat_only: false },
    when: When::Never,
};

static FROM_YOURS: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::You),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = card_with_shape(
    Card::InsultInjury,
    PrintedShape::Insult,
    &[
        Printed::Insult.abilities(&[Ability::spell().effect(&sequence(&[
            change_rule(&NO_PREVENTION, Duration::EndOfTurn),
            Effect::ReplaceDamage {
                matching: &FROM_YOURS,
                rewrite: Rewrite::Multiply(2),
                duration: Duration::EndOfTurn,
            },
        ]))]),
        Printed::Injury
            .abilities(&[Ability::spell()
                .targeting(&[
                    TargetSpec::creature(),
                    TargetSpec::one(
                        TargetKind::PermanentOrPlayer,
                        Filter::Types(Types::PLANESWALKER),
                    ),
                ])
                .effect(&sequence(&[
                    Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(2),
                    },
                    Effect::DealDamage {
                        to: Recipients::target(SpecIx::new(1)),
                        amount: Amount::Fixed(2),
                    },
                ]))])
            .wordings(&[Wording::of(0).joined(&[Join::And])])
            .casting(&[CastingOption::Aftermath]),
    ],
);
