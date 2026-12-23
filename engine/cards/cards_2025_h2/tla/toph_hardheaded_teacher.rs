// Generated from the card store by `just card header`: notes go below the end marker.
//! Toph, Hardheaded Teacher {2}{R}{G}
//! Legendary Creature — Human Warrior Ally, 3/4
//!
//! When Toph enters, you may discard a card. If you do, return target instant or sorcery card from
//! your graveyard to your hand.
//! Whenever you cast a spell, earthbend 1. If that spell is a Lesson, put an additional +1/+1
//! counter on that land. (Target land you control becomes a 0/0 creature with haste that's still a
//! land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield
//! tapped.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TophHardheadedTeacher
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &return_to_hand(target())),
        ]))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                Filter::Whose(&Players::You),
            ]),
        )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .target(&earthbend_target())
            .effect(&sequence(&[
                earthbend(target(), Amount::Fixed(1)),
                if_then(
                    Condition::Is(that_card(), Filter::Subtype(Subtype::Lesson)),
                    &add_counters(target(), CounterKind::PlusOne, 1),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
