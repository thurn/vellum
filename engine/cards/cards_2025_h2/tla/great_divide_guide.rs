// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Divide Guide {1}{G}
//! Creature — Human Scout Ally, 2/3
//!
//! Each land and Ally you control has "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreatDivideGuide
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::AnyOf(&[Filter::Types(Types::LAND), Filter::Subtype(Subtype::Ally)]),
            yours(),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUIDE: &str = Card::GreatDivideGuide;
    const MOUNTAIN: &str = Card::Mountain;
    const ELVES: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Mountain makes green mana under Great Divide Guide")
                .interaction(&[ELVES])
                .battlefield(P0, &[GUIDE, MOUNTAIN])
                .hand(P0, &[ELVES])
                .actions(&[
                    ME.casts(ELVES),
                    ME.tapped(MOUNTAIN, 1),
                    Resolve,
                    ME.controls(ELVES, 1),
                ]),
        ];
}
