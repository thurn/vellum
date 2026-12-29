// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood Trapper {1}{G}{U}
//! Creature — Elf Scout, 1/4
//!
//! Whenever a player attacks you, target attacking creature gets -2/-0 until end of turn.
//! Whenever a player attacks, if they aren't attacking you, that player chooses an attacking
//! creature. It gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKS_YOU: Trigger =
    Trigger::attack_with(Players::EachPlayer, Filter::Any, Declared::ANY.at_you());
/// Only the player who attacks has attacking creatures.
const ATTACKING_YOU: Objects = permanents(Filter::All(&[
    creature(),
    Filter::AttackingPlayer(&Players::You),
]));
const ATTACKING_CREATURE: Filter = Filter::All(&[creature(), Filter::Attacking]);

pub static CARD: CardDef = Printed::MirkwoodTrapper
    .abilities(&[
        Ability::triggered(&ATTACKS_YOU)
            .target(&TargetSpec::permanent(ATTACKING_CREATURE))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::attack(Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&ATTACKING_YOU),
                Comparison::AtMost,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[
                choose(
                    that_player(),
                    permanents(ATTACKING_CREATURE),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                modify(
                    those(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
