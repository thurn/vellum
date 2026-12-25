// Generated from the card store by `just card header`: notes go below the end marker.
//! Assault on Osgiliath {X}{R}{R}{R}
//! Sorcery
//!
//! Amass Orcs X, then Goblins and Orcs you control gain double strike and haste until end of turn.
//! (To amass Orcs X, put X +1/+1 counters on an Army you control. It's also an Orc. If you don't
//! control an Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssaultOnOsgiliath
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Amass {
            player: Players::You,
            army: crate::tokens::ORCS,
            count: Amount::X,
        },
        modify(
            permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Subtype(Subtype::Orc),
                ]),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(
                Keywords::DOUBLE_STRIKE.union(Keywords::HASTE),
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
