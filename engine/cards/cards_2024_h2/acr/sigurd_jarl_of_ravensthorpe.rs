// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigurd, Jarl of Ravensthorpe {R}{G}{W}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Vigilance, trample, lifelink
//! Boast — {1}: Put a lore counter on target Saga you control or remove one from it. (Activate only
//! if this creature attacked this turn and only once each turn.)
//! Whenever you put a lore counter on a Saga you control, put a +1/+1 counter on up to one other
//! target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_SAGA: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Saga), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::SigurdJarlOfRavensthorpe
    .keywords(
        Keywords::VIGILANCE
            .union(Keywords::TRAMPLE)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(TargetKind::Permanent, YOUR_SAGA))
            .effect(&Effect::Choice(ChoiceEffect::Counters(
                CounterChoice::PutOrRemoveCounter {
                    on: target(),
                    kind: CounterKind::Lore,
                },
            )))
            .boast(),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::Lore), vellum_card::Subject::A(YOUR_SAGA))
                    .whose(Players::You)
            },
        )
        .target(&TargetSpec::creature().other().optional())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIGURD: &str = Card::SigurdJarlOfRavensthorpe;
    const IXION: &str = Card::SummonIxion;
    const GROWTH: &str = Card::Battlegrowth;
    const FOREST: &str = Card::Forest;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A +1/+1 counter on a Saga doesn't trigger Sigurd")
                .interaction(&[IXION, GROWTH])
                .battlefield(P0, &[SIGURD, FOREST, PLAINS, PLAINS, PLAINS])
                .hand(P0, &[IXION, GROWTH])
                .actions(&[
                    ME.casts(IXION),
                    Resolve,
                    Action::order_trigger(P0, IXION, 0),
                    ME.target_count(0),
                    Resolve,
                    ME.casts(GROWTH),
                    ME.targets(IXION),
                    Resolve,
                    ME.counters(IXION, CounterKind::PlusOne, 1),
                    ME.counters(SIGURD, CounterKind::PlusOne, 0),
                ]),
        ];
}
