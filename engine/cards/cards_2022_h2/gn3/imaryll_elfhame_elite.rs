// Generated from the card store by `just card header`: notes go below the end marker.
//! Imaryll, Elfhame Elite {2}{G}{G}
//! Legendary Creature — Elf Warrior, 3/3
//!
//! Whenever Imaryll attacks, it gets +X/+X until end of turn, where X is the number of other Elves
//! you control.
//! You may have Imaryll assign its combat damage as though it weren't blocked.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_ELVES: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Elf),
    yours(),
]))));

pub static CARD: CardDef = Printed::ImaryllElfhameElite
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(&OTHER_ELVES, &OTHER_ELVES)],
                Duration::EndOfTurn,
            )),
        Ability::rule_change(&assigns_combat_damage(
            Objects::This,
            Assigns::AsThoughUnblocked,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
