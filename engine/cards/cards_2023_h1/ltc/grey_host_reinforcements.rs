// Generated from the card store by `just card header`: notes go below the end marker.
//! Grey Host Reinforcements {3}{W}
//! Creature — Spirit Soldier, 1/1
//!
//! Flying, ward {3}
//! When this creature enters, exile target player's graveyard. Put a number of +1/+1 counters on
//! this creature equal to the number of creature cards exiled this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreyHostReinforcements
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                exile(graveyard_of(&target_player())),
                Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Count(&Objects::Matching(
                        &Objects::Those,
                        Filter::Types(Types::CREATURE),
                    )),
                },
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOST: &str = Card::GreyHostReinforcements;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Grey Host counts only the creature cards it exiled")
                .hand(P0, &[HOST])
                .battlefield(
                    P0,
                    &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
                )
                .graveyard(P1, &[Prop::Vanilla, Prop::Instant])
                .actions(&[
                    ME.casts(HOST),
                    Resolve,
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.has(Zone::Exile, Prop::Vanilla, 1),
                    THEM.has(Zone::Exile, Prop::Instant, 1),
                    ME.counters(HOST, CounterKind::PlusOne, 1),
                ]),
        ];
}
