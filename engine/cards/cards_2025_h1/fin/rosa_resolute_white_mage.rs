// Generated from the card store by `just card header`: notes go below the end marker.
//! Rosa, Resolute White Mage {3}{W}
//! Legendary Creature — Human Noble Cleric, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. It
//! gains lifelink until end of turn. (Damage dealt by the creature also causes you to gain that
//! much life.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RosaResoluteWhiteMage
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
