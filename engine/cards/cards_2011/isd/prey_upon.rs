// Generated from the card store by `just card header`: notes go below the end marker.
//! Prey Upon {G}
//! Sorcery
//!
//! Target creature you control fights target creature you don't control. (Each deals damage equal
//! to its power to the other.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PreyUpon
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&fight(target(), nth_target(1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PREY: &str = Card::PreyUpon;
    const WURM: &str = Card::CrawWurm;
    const BEARS: &str = Card::BalduvianBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Prey Upon has Craw Wurm fight Balduvian Bears, which dies")
                .battlefield(P0, &[Card::Forest, WURM])
                .hand(P0, &[PREY])
                .library(P0, &[Card::Forest])
                .battlefield(P1, &[BEARS])
                .library(P1, &[Card::Mountain])
                .actions(&[
                    ME.casts(PREY),
                    Resolve,
                    ME.controls(WURM, 1),
                    THEM.has(Zone::Graveyard, BEARS, 1),
                ]),
        ];
}
