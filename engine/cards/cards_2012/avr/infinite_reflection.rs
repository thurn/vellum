// Generated from the card store by `just card header`: notes go below the end marker.
//! Infinite Reflection {5}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters attached to a creature, each other nontoken creature you control becomes a
//! copy of that creature.
//! Nontoken creatures you control enter as a copy of enchanted creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HOST: Filter = creature();

const YOURS: Filter = Filter::All(&[nontoken(), creature(), yours()]);

pub static CARD: CardDef = Printed::InfiniteReflection
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&const { Trigger::this_enters_attached(&HOST) }).effect(&become_copy(
            permanents(Filter::All(&[
                nontoken(),
                creature(),
                yours(),
                Filter::Not(&Filter::OneOf(&that_card())),
            ])),
            that_card(),
            Duration::Indefinite,
        )),
        Ability::replacing(&const { Replacement::enter_as_copies_of_host(&YOURS) }),
    ])
    .card();
