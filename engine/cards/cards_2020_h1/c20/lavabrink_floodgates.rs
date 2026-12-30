// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavabrink Floodgates {3}{R}
//! Artifact
//!
//! {T}: Add {R}{R}.
//! At the beginning of each player's upkeep, that player may put a doom counter on this artifact or
//! remove a doom counter from it. Then if it has three or more doom counters on it, sacrifice this
//! artifact. When you do, it deals 6 damage to each creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THREE_DOOM: Condition = Condition::Compare(
    Amount::Counters(this(), CounterKind::Doom),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

static ADD_OR_REMOVE: Effect = one_of_by(
    that_player(),
    &[
        add_counters(this(), CounterKind::Doom, 1),
        remove_counters(this(), CounterKind::Doom, 1),
    ],
);

pub static CARD: CardDef = Printed::LavabrinkFloodgates
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Red, 2)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                may(that_player(), &ADD_OR_REMOVE),
                if_then(
                    THREE_DOOM,
                    &sequence(&[sacrifice(this()), reflexive(Condition::Did, 2)]),
                ),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(creature())),
            amount: Amount::Fixed(6),
        }),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen]).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::It),
        (4, Reference::Name),
        (5, Reference::It),
    ])])
    .card();
