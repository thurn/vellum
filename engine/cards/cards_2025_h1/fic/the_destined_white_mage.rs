// Generated from the card store by `just card header`: notes go below the end marker.
//! The Destined White Mage {2}{W}
//! Legendary Creature — Human Cleric, 2/3
//!
//! Lifelink
//! {W}, {T}: Another target creature you control gains lifelink until end of turn.
//! Whenever you gain life, put a +1/+1 counter on target creature you control. If you have a full
//! party, put three +1/+1 counters on that creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheDestinedWhiteMage
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&if_else(
                Condition::Compare(
                    Amount::Party(Players::You),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &add_counters(target(), CounterKind::PlusOne, 3),
                &add_counters(target(), CounterKind::PlusOne, 1),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
