// Generated from the card store by `just card header`: notes go below the end marker.
//! Webstrike Elite {G}{G}
//! Creature — Insect Archer, 3/3
//!
//! Reach
//! Cycling {X}{G}{G} ({X}{G}{G}, Discard this card: Draw a card.)
//! When you cycle this card, destroy up to one target artifact or enchantment with mana value X.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WebstrikeElite
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::cycling(mana("{X}{G}{G}")),
        Ability::when_cycled(&destroy(target())).target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                mana_value_is_x(),
            ]),
        )),
    ])
    .card();
