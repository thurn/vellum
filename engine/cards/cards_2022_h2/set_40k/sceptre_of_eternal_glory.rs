// Generated from the card store by `just card header`: notes go below the end marker.
//! Sceptre of Eternal Glory {4}
//! Legendary Artifact
//!
//! {T}: Add one mana of any color.
//! {T}: Add three mana of any one color. Activate only if you control three or more lands with the
//! same name.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THREE_LANDS_SHARE_A_NAME: Condition = Condition::ShareNameAtLeast {
    among: &permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
    count: 3,
};

pub static CARD: CardDef = Printed::SceptreOfEternalGlory
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::tap_for_mana(ManaSet::any_color(3)).only_if(&THREE_LANDS_SHARE_A_NAME),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCEPTRE: &str = Card::SceptreOfEternalGlory;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("three lands with one name let the Sceptre add three mana")
            .battlefield(P0, &[SCEPTRE, Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[Card::CrawWurm])
            .actions(&[
                ME.activates(SCEPTRE, 1),
                ME.chooses_color(Colors::GREEN),
                ME.mana(ManaColor::Green, 3),
                ME.casts(Card::CrawWurm),
                Resolve,
                ME.controls(Card::CrawWurm, 1),
                ME.tapped(SCEPTRE, 1),
            ]),
        Scenario::new("two lands with one name and a third do not let it add three")
            .battlefield(P0, &[SCEPTRE, Card::Forest, Card::Forest, Card::Plains])
            // Ornithopter costs nothing, so that player 0 keeps priority.
            .hand(P0, &[Card::CrawWurm, Card::Ornithopter])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: Card::CrawWurm,
                available: false,
            })]),
    ];
}
