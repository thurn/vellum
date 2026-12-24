// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Baron {1}{B}{B}
//! Creature — Zombie Wizard, 2/2
//!
//! Skeletons you control and other Zombies you control get +1/+1 and have deathtouch. (Any amount
//! of damage they deal to a creature is enough to destroy it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathBaron
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::AnyOf(&[
            Filter::All(&[Filter::Subtype(Subtype::Skeleton), yours()]),
            Filter::All(&[
                Filter::Subtype(Subtype::Zombie),
                yours(),
                Filter::Not(&Filter::OneOf(&Objects::This)),
            ]),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::DEATHTOUCH),
        ],
    })])
    .card();
