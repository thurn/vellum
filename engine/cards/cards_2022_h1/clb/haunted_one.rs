// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted One {2}{B}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever this creature becomes tapped, it and other creatures
//! you control that share a creature type with it each get +2/+0 and gain undying until end of
//! turn." (When a creature with undying dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It and other creatures you control that share a creature type with it", of the creature that
/// became tapped. It gets the bonus whoever controls it by then.
const HAUNTED: Objects = permanents(Filter::AnyOf(&[
    Filter::OneOf(&Objects::This),
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::ANOTHER,
        Filter::Whose(&Players::You),
        Filter::SharesCreatureTypeWithObjects(&Objects::This),
    ]),
]));

pub static CARD: CardDef = Printed::HauntedOne
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&modify(
            HAUNTED,
            &[Modification::ModifyPt(2, 0), Modification::grant(1)],
            Duration::EndOfTurn,
        )),
        Ability::undying(),
    ])
    .card();
