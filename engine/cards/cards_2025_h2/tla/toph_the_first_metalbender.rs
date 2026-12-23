// Generated from the card store by `just card header`: notes go below the end marker.
//! Toph, the First Metalbender {1}{R}{G}{W}
//! Legendary Creature — Human Warrior Ally, 3/3
//!
//! Nontoken artifacts you control are lands in addition to their other types. (They don't gain the
//! ability to {T} for mana.)
//! At the beginning of your end step, earthbend 2. (Target land you control becomes a 0/0 creature
//! with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return
//! it to the battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TophTheFirstMetalbender
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddTypes(Types::LAND)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&earthbend_target())
            .effect(&earthbend(target(), Amount::Fixed(2))),
    ])
    .card();
