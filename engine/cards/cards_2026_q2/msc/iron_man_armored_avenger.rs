// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Man, Armored Avenger {3}{U}
//! Legendary Artifact Creature — Human Hero, 2/2
//!
//! Flying
//! Whenever you draw a card, put a +1/+1 counter on target creature.
//! Whenever Iron Man attacks, other attacking modified creatures gain flying until end of turn.
//! (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronManArmoredAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) })
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        whenever_attacks(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Modified,
            ]))),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
