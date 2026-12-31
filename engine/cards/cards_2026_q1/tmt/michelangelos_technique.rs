// Generated from the card store by `just card header`: notes go below the end marker.
//! Michelangelo's Technique {4}{G}
//! Sorcery
//!
//! Sneak {3}{G} (You may cast this spell for {3}{G} if you also return an unblocked attacker you
//! control to hand during the declare blockers step.)
//! Look at the top eight cards of your library. Put up to two creature cards with total mana value
//! 6 or less from among them onto the battlefield and the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MichelangelosTechnique
    .abilities(&[Ability::spell().effect(&sequence(&[
        look_at(you(), top_of_library(&Players::You, 8)),
        choose_up_to_total(
            you(),
            Objects::Matching(&Objects::LookedAt, creature()),
            2,
            (Stat::ManaValue, &Amount::Fixed(6)),
            Prompt::new(Purpose::Look).places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&onto_battlefield_under(those(), you())),
        put_into_library(Objects::LookedAt, LibraryPosition::BottomRandom),
    ]))])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{3}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TECHNIQUE: &str = Card::MichelangelosTechnique;
    const FOREST: &str = Card::Forest;
    const BEARS: &str = Card::GrizzlyBears;
    const LIONS: &str = Card::SavannahLions;
    const DREADMAW: &str = Card::ColossalDreadmaw;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two creatures within total mana value 6 enter from the top eight")
            .hand(P0, &[TECHNIQUE])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
            .library(P0, &[BEARS, DREADMAW, LIONS, FOREST])
            .actions(&[
                ME.casts(TECHNIQUE),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(LIONS),
                ME.controls(BEARS, 1),
                ME.controls(LIONS, 1),
                ME.controls(DREADMAW, 0),
            ]),
        Scenario::new("choosing no creature puts every card back")
            .hand(P0, &[TECHNIQUE])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
            .library(P0, &[BEARS, FOREST])
            .actions(&[
                ME.casts(TECHNIQUE),
                Resolve,
                ME.done_picking(),
                ME.controls(BEARS, 0),
            ]),
        Scenario::new("an empty library leaves nothing to choose")
            .hand(P0, &[TECHNIQUE])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST])
            .library(P0, &[])
            .actions(&[
                ME.casts(TECHNIQUE),
                Resolve,
                ME.has(Zone::Graveyard, TECHNIQUE, 1),
            ]),
    ];
}
