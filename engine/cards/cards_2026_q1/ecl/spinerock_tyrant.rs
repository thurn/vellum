// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinerock Tyrant {3}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Whenever you cast an instant or sorcery spell with a single target, you may copy it. If you do,
//! those spells gain wither. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinerockTyrant
    .keywords(Keywords::FLYING.union(Keywords::WITHER))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .triggers_while(&Condition::HasSingleTarget(Objects::TriggeredOn))
            .effect(&sequence(&[
                may(you(), &copy_spell(Objects::TriggeredOn)),
                if_then(
                    if_you_do(),
                    &modify(
                        Objects::And(&Objects::TriggeredOn, &Objects::Those),
                        &[Modification::AddKeywords(Keywords::WITHER)],
                        Duration::Indefinite,
                    ),
                ),
            ])),
    ])
    .card();
