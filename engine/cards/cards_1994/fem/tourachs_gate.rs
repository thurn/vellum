// Generated from the card store by `just card header`: notes go below the end marker.
//! Tourach's Gate {1}{B}{B}
//! Enchantment — Aura
//!
//! Enchant land you control
//! Sacrifice a Thrull: Put three time counters on this Aura.
//! At the beginning of your upkeep, remove a time counter from this Aura. If there are no time
//! counters on this Aura, sacrifice it.
//! Tap enchanted land: Attacking creatures you control get +2/-1 until end of turn. Activate only
//! if enchanted land is untapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TourachsGate
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Thrull,
        ))]))
        .effect(&add_counters(this(), CounterKind::Time, 3)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            remove_counters(this(), CounterKind::Time, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Time),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &sacrifice(this()),
            ),
        ])),
        Ability::activated(Cost::part(&CostPart::tap_n(
            Filter::OneOf(&Objects::AttachedTo),
            1,
        )))
        .only_if(&Condition::Is(Objects::AttachedTo, untapped()))
        .effect(&modify(
            permanents_controlled_by(
                &Players::You,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ),
            &[Modification::ModifyPt(2, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
