// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghired, Mirror of the Wilds {R}{G}{W}
//! Legendary Creature — Human Shaman, 3/3
//!
//! Haste
//! Nontoken creatures you control have "{T}: Create a token that's a copy of target token you
//! control that entered this turn."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhiredMirrorOfTheWilds
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            creature(),
            yours(),
            Filter::Not(&Filter::Token),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Token,
            yours(),
            Filter::EnteredThisTurn,
        ])))
        .effect(&create_copy(you(), target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GHIRED: &str = Card::GhiredMirrorOfTheWilds;
    const ALARM: &str = "Raise the Alarm";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ghired copies a token that entered this turn")
                .interaction(&[ALARM])
                .battlefield(P0, &[GHIRED, Card::Plains, Card::Plains])
                .hand(P0, &[ALARM])
                .actions(&[
                    ME.casts(ALARM),
                    Resolve,
                    Action::activate_granted(P0, GHIRED, 0),
                    Resolve,
                    ME.has(Zone::Battlefield, "Soldier Token", 3),
                ]),
        ];
}
