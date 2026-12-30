// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern of Revealing {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {4}, {T}: Look at the top card of your library. If it's a land card, you may put it onto the
//! battlefield tapped. If you don't put the card onto the battlefield, you may put it on the bottom
//! of your library.
// End of the generated card header.

use crate::prelude::*;

const TOP: Objects = top_of_library(&Players::You, 1);

const MAY_BOTTOM: Effect = may(you(), &put_into_library(TOP, LibraryPosition::Bottom));

pub static CARD: CardDef = Printed::LanternOfRevealing
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&sequence(&[
            look_at(you(), TOP),
            if_else(
                Condition::Is(TOP, Filter::Types(Types::LAND)),
                &sequence(&[
                    may(
                        you(),
                        &put_onto_battlefield(&PutOnto {
                            tapped: true,
                            ..onto_battlefield(TOP)
                        }),
                    ),
                    if_then(Condition::Not(&Condition::Did), &MAY_BOTTOM),
                ]),
                &MAY_BOTTOM,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
