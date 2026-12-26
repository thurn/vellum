// Generated from the card store by `just card header`: notes go below the end marker.
//! Volo, Guide to Monsters {2}{G}{U}
//! Legendary Creature — Human Wizard, 3/2
//!
//! Whenever you cast a creature spell that doesn't share a creature type with a creature you
//! control or a creature card in your graveyard, copy that spell. (A copy of a creature spell
//! becomes a token.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "A creature you control".
const YOUR_CREATURE: Filter = Filter::All(&[creature(), yours()]);

/// "A creature card in your graveyard".
const BURIED_CREATURE: Objects = cards_in(Zone::Graveyard, &Players::You, creature());

/// "A creature spell that doesn't share a creature type with" either of them, read once, as the
/// spell is cast.
static NEW_MONSTER: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        creature(),
        Filter::Not(&Filter::AnyOf(&[
            Filter::SharesCreatureTypeWith(&YOUR_CREATURE),
            Filter::SharesCreatureTypeWithObjects(&BURIED_CREATURE),
        ])),
    ]),
);

pub static CARD: CardDef = Printed::VoloGuideToMonsters
    .abilities(&[
        Ability::triggered(&NEW_MONSTER).effect(&copy_spell_keeping_targets(Objects::TriggeredOn))
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VOLO: &str = Card::VoloGuideToMonsters;

    pub const SCENARIOS: &[Scenario] = &[
        // The Elf that an opponent controls and the one in their graveyard don't matter.
        Scenario::new("Volo copies a creature spell that shares no creature type with yours")
            .interaction(&[Card::LlanowarElves])
            .battlefield(P0, &[VOLO, Card::Forest])
            .battlefield(P1, &[Card::LlanowarElves])
            .graveyard(P0, &[Card::HillGiant])
            .graveyard(P1, &[Card::LlanowarElves])
            .hand(P0, &[Card::LlanowarElves])
            .actions(&[
                ME.casts(Card::LlanowarElves),
                stack(2),
                Resolve,
                Resolve,
                Resolve,
                ME.controls(Card::LlanowarElves, 2),
            ]),
        Scenario::new(
            "Volo copies no spell that shares a type with a creature card in a graveyard",
        )
        .interaction(&[Card::ElvishVisionary, Card::LlanowarElves])
        .battlefield(P0, &[VOLO, Card::Forest])
        .graveyard(P0, &[Card::ElvishVisionary])
        .hand(P0, &[Card::LlanowarElves])
        .actions(&[
            ME.casts(Card::LlanowarElves),
            stack(1),
            Resolve,
            ME.controls(Card::LlanowarElves, 1),
        ]),
        Scenario::new("Volo copies no spell that shares a type with a creature you control")
            .interaction(&[Card::ElvishVisionary, Card::LlanowarElves])
            .battlefield(P0, &[VOLO, Card::ElvishVisionary, Card::Forest])
            .hand(P0, &[Card::LlanowarElves])
            .actions(&[
                ME.casts(Card::LlanowarElves),
                stack(1),
                Resolve,
                ME.controls(Card::LlanowarElves, 1),
            ]),
    ];
}
