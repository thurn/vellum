// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man, To the Rescue {2}{G/W}
//! Legendary Creature — Spider Human Hero, 3/2
//!
//! Flash
//! Reach, vigilance
//! No One Dies! — When Spider-Man enters, you may tap him. When you do, another target nonattacking
//! creature you control gains indestructible until end of turn. (Damage and effects that say
//! "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManToTheRescue
    .keywords(
        Keywords::FLASH
            .union(Keywords::REACH)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &Effect::Tap(this())),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::permanent(Filter::All(&[
                    creature_you_control(),
                    Filter::Not(&Filter::Attacking),
                ]))
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "No One Dies!")])
    .card();
