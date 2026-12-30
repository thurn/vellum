// Generated from the card store by `just card header`: notes go below the end marker.
//! Gyrus, Waker of Corpses {X}{B}{R}{G}
//! Legendary Creature — Hydra, 0/0
//!
//! Gyrus enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast it.
//! Whenever Gyrus attacks, you may exile target creature card with lesser power from your
//! graveyard. If you do, create a token that's a copy of that card and that's tapped and attacking.
//! Exile the token at end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature card with lesser power from your graveyard."
const LESSER_CREATURE_CARD: TargetSpec = TargetSpec::one(
    TargetKind::GraveyardCard,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
    ]),
);

pub static CARD: CardDef = Printed::GyrusWakerOfCorpses
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&LESSER_CREATURE_CARD)
            .effect(&sequence(&[
                may(you(), &exile(target())),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        create_copies_arriving(
                            you(),
                            those(),
                            Amount::Fixed(1),
                            None,
                            &Arrival::attacking(each_opponent()),
                        ),
                        delay_with(2, those()),
                    ]),
                ),
            ])),
        // "Exile the token at end of combat."
        Ability::triggered(
            &const { Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next() },
        )
        .effect(&exile(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
