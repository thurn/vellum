// Generated from the card store by `just card header`: notes go below the end marker.
//! Shagrat, Loot Bearer {2}{B}{R}
//! Legendary Creature — Orc Soldier, 4/4
//!
//! Whenever Shagrat attacks, attach up to one target Equipment to it. Then amass Orcs X, where X is
//! the number of Equipment attached to Shagrat. (Control of the Equipment doesn't change. To amass
//! Orcs X, put X +1/+1 counters on an Army you control. It's also an Orc. If you don't control an
//! Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShagratLootBearer
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Equipment),
        ))
        .effect(&sequence(&[
            attach(target(), this()),
            Effect::Amass {
                player: you(),
                army: crate::tokens::ORCS,
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
