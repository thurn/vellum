// Generated from the card store by `just card header`: notes go below the end marker.
//! Shay Cormac {W}{B}
//! Legendary Creature — Human Knight Rogue, 1/1
//!
//! {1}: Permanents your opponents control lose hexproof, indestructible, protection, shroud, and
//! ward until end of turn.
//! Whenever a creature an opponent controls becomes the target of a spell or ability you control,
//! put a bounty counter on that creature.
//! Whenever a creature with a bounty counter on it dies, put two +1/+1 counters on Shay Cormac.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        with_counter(CounterKind::Bounty),
    ])),
);

pub static CARD: CardDef = Printed::ShayCormac
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            permanents(Filter::Whose(&Players::EachOpponent)),
            &[
                Modification::LoseKeywords(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE)),
                Modification::LoseProtection,
                Modification::LoseKeywords(Keywords::SHROUD),
                Modification::LoseWard,
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::BecomesTarget,
                    vellum_card::Subject::A(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ])),
                )
                .whose(Players::You)
            },
        )
        .effect(&add_counters(that_card(), CounterKind::Bounty, 1)),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(2).refers(&[(0, Reference::It), (1, Reference::Name)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
