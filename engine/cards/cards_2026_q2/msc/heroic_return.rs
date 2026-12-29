// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroic Return {5}{W}
//! Instant
//!
//! This spell costs {2} less to cast if a creature is attacking you.
//! Return target creature card from your graveyard to the battlefield. If a Hero enters this way,
//! it enters with two additional +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENTERS_WITH_COUNTERS: PutOnto = PutOnto {
    counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
    ..onto_battlefield(target())
};

pub static CARD: CardDef = Printed::HeroicReturn
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&exists(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AttackingPlayer(&Players::You),
        ])))),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::Bring(Bring::ReturnCountedByFilter {
                put: &ENTERS_WITH_COUNTERS,
                only: &[(CounterKind::PlusOne, &Filter::Subtype(Subtype::Hero))],
            })),
    ])
    .card();
