// Generated from the card store by `just card header`: notes go below the end marker.
//! Sporogenesis {3}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a fungus counter on target nontoken creature.
//! Whenever a creature with a fungus counter on it dies, create a 1/1 green Saproling creature
//! token for each fungus counter on that creature.
//! When this enchantment leaves the battlefield, remove all fungus counters from all creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sporogenesis
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        with_counter(CounterKind::Fungus),
    ])),
);
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::Sporogenesis
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
            ))
            .effect(&may(you(), &add_counters(target(), CounterKind::Fungus, 1))),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens_arriving(
            you(),
            &SAPROLING,
            Amount::Counters(Objects::TriggeredOn, CounterKind::Fungus),
            Arrival::NONE,
        )),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::Counters(
            CounterEffect::RemoveCounters {
                objects: permanents(Filter::Types(Types::CREATURE)),
                kind: Some(CounterKind::Fungus),
                count: Amount::AllCounters(&permanents(Filter::Types(Types::CREATURE))),
                up_to: false,
            },
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card()
    .creating(&[&SAPROLING]);
