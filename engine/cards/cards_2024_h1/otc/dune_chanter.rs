// Generated from the card store by `just card header`: notes go below the end marker.
//! Dune Chanter {2}{G}
//! Creature — Plant Druid, 2/3
//!
//! Reach
//! Lands you control and land cards you own that aren't on the battlefield are Deserts in addition
//! to their other types.
//! Lands you control have "{T}: Add one mana of any color."
//! {T}: Mill two cards. You gain 1 life for each land card milled this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuneChanter
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[land(), yours()])),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Desert)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[land(), yours()])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::TAP).effect(&sequence(&[
            mill(you(), 2),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&Objects::Matching(&Objects::Those, land())),
            },
        ])),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
