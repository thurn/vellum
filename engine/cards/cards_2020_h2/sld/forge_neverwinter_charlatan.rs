// Generated from the card store by `just card header`: notes go below the end marker.
//! Forge, Neverwinter Charlatan {3}{B}
//! Legendary Creature — Human Rogue, 2/4
//!
//! Menace
//! Ward—Sacrifice a creature.
//! Evin gets +2/+0 for each Treasure you control.
//! Whenever one or more players sacrifice one or more creatures, you create a tapped Treasure
//! token. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TREASURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Treasure),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::ForgeNeverwinterCharlatan
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice(creature())])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Times(2, &TREASURES),
                &Amount::Fixed(0),
            )],
        }),
        Ability::triggered(
            &const {
                Trigger::sacrifices(Players::EachPlayer, vellum_card::Subject::A(creature()))
                    .batched()
            },
        )
        .triggers_once_each_turn()
        .effect(&create_tapped_tokens(you(), &crate::tokens::TREASURE, 1)),
    ])
    .card()
    .creating(&[&crate::tokens::TREASURE]);
