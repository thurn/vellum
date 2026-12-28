//! Rules-library scenarios for cards that have an Adventure ([CR 716.2a]): returned from a
//! graveyard, taken from among milled cards, counted for damage and for a cost, cast for less,
//! moved out of exile and read there by a static ability. Also a card that may be cast from a
//! graveyard only as its Adventure ([CR 716.3]).
//!
//! [CR 716.2a]: https://yawgatog.com/resources/magic-rules/#R7162a
//! [CR 716.3]: https://yawgatog.com/resources/magic-rules/#R7163

use vellum_card::FaceIx;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BELUNA: &str = names::BELUNA_GRANDSQUALL;
const INN: &str = names::EDGEWALL_INN;
const FIREBOLT: &str = names::FRANTIC_FIREBOLT;
const HEARTH: &str = names::HEARTH_ELEMENTAL;
const SENTINEL: &str = names::SENTINEL_OF_LOST_LORE;
const GALEFANG: &str = names::HOWLING_GALEFANG;
const DREADKNIGHT: &str = names::MOSSWOOD_DREADKNIGHT;
/// A {1}{B} creature with a {R} sorcery Adventure.
const SELL_SWORD: &str = names::CALLOUS_SELL_SWORD;
/// First strike, protection from red.
const SILVER_KNIGHT: &str = names::SILVER_KNIGHT;
/// First strike, protection from black.
const WHITE_KNIGHT: &str = names::WHITE_KNIGHT;

/// A {1}{G} creature with a sorcery Adventure.
const FAMILIAR: &str = names::BRAMBLE_FAMILIAR;
/// A {4}{G} 5/5 whose Adventure is a {2}{B} instant that gives -2/-2.
const HUNTER: &str = names::GINGERBREAD_HUNTER;
/// A {1}{U} 1/3 with a {1}{U} instant Adventure.
const PRANKSTER: &str = names::PICKLOCK_PRANKSTER;

/// A {1}{U} creature with no abilities.
const VANILLA: &str = props::VANILLA.card;
const INSTANT: &str = props::INSTANT.card;
const SORCERY: &str = props::SORCERY.card;
const SHOCK: &str = names::SHOCK;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

/// Player 0 can cast `card` from `zone` now, or can't.
const fn castable(card: &'static str, zone: Zone, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

const RETURNED: &[Scenario] = &[Scenario::new(
    "Edgewall Inn returns a card that has an Adventure from its controller's graveyard",
)
.interaction(&[FAMILIAR, HUNTER, PRANKSTER])
.battlefield(P0, &[INN, FOREST, FOREST, FOREST])
.graveyard(P0, &[FAMILIAR, HUNTER, VANILLA, INSTANT])
.graveyard(P1, &[PRANKSTER])
.actions(&[
    ME.activates(INN, 3),
    // The two cards that have an Adventure, and neither the others nor the opponent's.
    ME.deciding(DecisionKind::Target, 2),
    ME.targets(FAMILIAR),
    Resolve,
    ME.has(Zone::Hand, FAMILIAR, 1),
    ME.has(Zone::Graveyard, HUNTER, 1),
    ME.has(Zone::Graveyard, INN, 1),
])];

/// "If you cast an adventurer card as an Adventure, use only its alternative characteristics":
/// the Adventure is no permanent spell, so it costs as much as before.
const CHEAPER_AND_MILLED: &[Scenario] = &[
    Scenario::new("Beluna Grandsquall makes a permanent spell that has an Adventure cheaper")
        .interaction(&[HUNTER, PRANKSTER])
        .battlefield(P0, &[BELUNA, FOREST, FOREST, FOREST, FOREST, ISLAND])
        .hand(P0, &[HUNTER, VANILLA, PRANKSTER])
        .actions(&[
            ME.casts(HUNTER),
            Resolve,
            ME.controls(HUNTER, 1),
            ME.tapped(FOREST, 4),
            // Its enters ability makes a Food.
            Resolve,
            // One Island is left: enough for the Prankster at {U}, and not for the other creature.
            castable(VANILLA, Zone::Hand, false),
            ME.casts(PRANKSTER),
            Resolve,
            ME.controls(PRANKSTER, 1),
        ]),
    Scenario::new("Beluna Grandsquall leaves the price of an Adventure alone")
        .interaction(&[PRANKSTER])
        .battlefield(P0, &[BELUNA, ISLAND])
        .hand(P0, &[PRANKSTER])
        .actions(&[
            // To pass, or to cast the creature for {U}: its {1}{U} instant costs too much.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("Beluna Grandsquall leaves an opponent's spells alone")
        .interaction(&[PRANKSTER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BELUNA])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[PRANKSTER, SWAMP])
        // To pass, or to play the Swamp: one Island pays for neither face of the card.
        .actions(&[THEM.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("Seek Thrills takes every milled card that has an Adventure")
        .interaction(&[FAMILIAR, HUNTER, PRANKSTER])
        .battlefield(P0, &[FOREST, FOREST, ISLAND, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BELUNA])
        .library(
            P0,
            &[
                FAMILIAR, VANILLA, HUNTER, INSTANT, ISLAND, ISLAND, ISLAND, PRANKSTER,
            ],
        )
        .actions(&[
            ME.casts_face(BELUNA, FaceIx::BACK),
            Resolve,
            ME.has(Zone::Hand, FAMILIAR, 1),
            ME.has(Zone::Hand, HUNTER, 1),
            ME.has(Zone::Graveyard, VANILLA, 1),
            ME.has(Zone::Graveyard, INSTANT, 1),
            ME.has_cards(Zone::Hand, 2),
            ME.library_top(&[PRANKSTER]),
            ME.has(Zone::Exile, BELUNA, 1),
        ]),
];

/// X is 2 and one for each instant, sorcery or card that has an Adventure, so 4 here or 5.
const fn firebolt(name: &'static str, graveyard: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .interaction(&[FAMILIAR, HUNTER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FIREBOLT])
        .graveyard(P0, graveyard)
        .graveyard(P1, &[INSTANT, SORCERY, FAMILIAR])
        .battlefield(P1, &[HUNTER])
}

const COUNTED_FOR_DAMAGE: &[Scenario] = &[
    firebolt(
        "Frantic Firebolt counts instants, sorceries and cards that have an Adventure",
        &[INSTANT, SORCERY, FAMILIAR, VANILLA],
    )
    .actions(&[
        ME.casts(FIREBOLT),
        Resolve,
        THEM.has(Zone::Graveyard, HUNTER, 1),
    ]),
    firebolt(
        "Frantic Firebolt counts neither itself nor other cards",
        &[INSTANT, FAMILIAR, VANILLA, ISLAND],
    )
    .actions(&[ME.casts(FIREBOLT), Resolve, THEM.controls(HUNTER, 1)]),
];

const COUNTED_FOR_A_COST: &[Scenario] = &[
    Scenario::new("Hearth Elemental costs {1} less for each card it counts")
        .interaction(&[FAMILIAR])
        .battlefield(P0, &[MOUNTAIN; 3])
        .hand(P0, &[HEARTH])
        .graveyard(P0, &[INSTANT, SORCERY, FAMILIAR, VANILLA])
        .actions(&[
            ME.casts(HEARTH),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            ME.controls(HEARTH, 1),
        ]),
    Scenario::new("Stoke Genius discards the hand and then draws two cards")
        .battlefield(P0, &[MOUNTAIN; 2])
        .hand(P0, &[HEARTH, INSTANT, VANILLA])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts_face(HEARTH, FaceIx::BACK),
            Resolve,
            ME.has(Zone::Graveyard, INSTANT, 1),
            ME.has(Zone::Graveyard, VANILLA, 1),
            ME.has(Zone::Hand, ISLAND, 2),
            ME.has(Zone::Exile, HEARTH, 1),
        ]),
];

/// Player 0 chooses the mode printed at `index`, counted from 0.
const fn mode(index: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

const OUT_OF_EXILE: &[Scenario] = &[
    Scenario::new("Sentinel of Lost Lore moves cards that have an Adventure out of exile")
        .interaction(&[FAMILIAR, PRANKSTER])
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[SENTINEL])
        .exile(P0, &[FAMILIAR, VANILLA])
        .exile(P1, &[PRANKSTER, INSTANT])
        .graveyard(P1, &[VANILLA])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(SENTINEL),
            Resolve,
            mode(0),
            mode(1),
            mode(2),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Hand, FAMILIAR, 1),
            ME.has(Zone::Exile, VANILLA, 1),
            THEM.has(Zone::Exile, PRANKSTER, 0),
            THEM.library_top(&[ISLAND, PRANKSTER]),
            THEM.has(Zone::Exile, INSTANT, 1),
            THEM.has(Zone::Exile, VANILLA, 1),
        ]),
    Scenario::new("Sentinel of Lost Lore must exile a graveyard when no exiled card fits")
        .interaction(&[FAMILIAR])
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[SENTINEL])
        .exile(P0, &[VANILLA])
        .exile(P1, &[INSTANT])
        .graveyard(P1, &[FAMILIAR])
        .actions(&[
            ME.casts(SENTINEL),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Exile, FAMILIAR, 1),
        ]),
];

/// The haste ends as the last such card leaves exile ([CR 611.3a]): "it applies at any given moment
/// to whatever its text indicates."
///
/// [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
const OWNED_IN_EXILE: &[Scenario] = &[
    Scenario::new("Howling Galefang attacks at once while you own an exiled Adventure card")
        .interaction(&[FAMILIAR])
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[GALEFANG])
        .exile(P0, &[FAMILIAR])
        .actions(&[
            ME.casts(GALEFANG),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GALEFANG),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
    Scenario::new("Howling Galefang waits when an opponent owns the exiled Adventure card")
        .interaction(&[FAMILIAR])
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[GALEFANG])
        .exile(P0, &[VANILLA])
        .exile(P1, &[FAMILIAR])
        .actions(&[
            ME.casts(GALEFANG),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Casting the exiled card takes Howling Galefang's haste away")
        .interaction(&[HUNTER])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, SWAMP,
                SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[GALEFANG, HUNTER])
        .battlefield(P1, &[VANILLA])
        .actions(&[
            ME.casts_face(HUNTER, FaceIx::BACK),
            Resolve,
            ME.has(Zone::Exile, HUNTER, 1),
            ME.casts(GALEFANG),
            Resolve,
            ME.casts(HUNTER),
            Resolve,
            Resolve,
            ME.controls(HUNTER, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
];

/// Player 0's Dreadknight dies to their own Shock in their first main phase, and the trigger
/// resolves.
const fn dreadknight(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[SHOCK])
        .battlefield(P0, &[DREADKNIGHT, MOUNTAIN, SWAMP, SWAMP, FOREST, FOREST])
        .hand(P0, &[SHOCK])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
}

const ONLY_AS_AN_ADVENTURE: &[Scenario] = &[
    dreadknight("Mosswood Dreadknight is cast from the graveyard as an Adventure and then again")
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(DREADKNIGHT),
            Resolve,
            stack(1),
            Resolve,
            // To pass, or to cast Dread Whispers: the creature stays in the graveyard.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts_face(DREADKNIGHT, FaceIx::BACK),
            Resolve,
            ME.life(19),
            ME.has(Zone::Hand, ISLAND, 1),
            ME.has(Zone::Exile, DREADKNIGHT, 1),
            ME.casts(DREADKNIGHT),
            Resolve,
            ME.controls(DREADKNIGHT, 1),
        ]),
    dreadknight("Mosswood Dreadknight's permission lasts through its owner's next turn").actions(
        &[
            ME.casts(SHOCK),
            ME.targets(DREADKNIGHT),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::PostcombatMain),
            ME.casts_face(DREADKNIGHT, FaceIx::BACK),
            Resolve,
            ME.life(19),
            ME.has(Zone::Exile, DREADKNIGHT, 1),
        ],
    ),
    dreadknight("Mosswood Dreadknight's permission is over the turn after that").actions(&[
        ME.casts(SHOCK),
        ME.targets(DREADKNIGHT),
        Resolve,
        Resolve,
        advance_to(5, TurnStep::PrecombatMain),
        castable(DREADKNIGHT, Zone::Graveyard, false),
        ME.has(Zone::Graveyard, DREADKNIGHT, 1),
    ]),
    // It is put into its owner's graveyard, which is not "your graveyard" for the player who
    // controlled it.
    Scenario::new("Whoever stole Mosswood Dreadknight can't cast it from its owner's graveyard")
        .interaction(&[SHOCK, names::TRAITOROUS_INSTINCT])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[SHOCK, names::TRAITOROUS_INSTINCT])
        .battlefield(P1, &[DREADKNIGHT])
        .actions(&[
            ME.casts(names::TRAITOROUS_INSTINCT),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(DREADKNIGHT),
            Resolve,
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, DREADKNIGHT, 1),
            ME.deciding(DecisionKind::Priority, 1),
        ]),
];

/// Burn Together is red, the color of its own mana cost ([CR 716.3b]: "While on the stack as
/// an Adventure, the spell has only its alternative characteristics."), so the creature with
/// protection from black is its target and the one with protection from red is not. The creature
/// that deals the damage is still black.
///
/// [CR 716.3b]: https://yawgatog.com/resources/magic-rules/#R7163b
const OWN_COLOR: &[Scenario] = &[Scenario::new(
    "Burn Together can't target protection from red, though its creature is black",
)
.interaction(&[SILVER_KNIGHT, WHITE_KNIGHT])
.battlefield(P0, &[SELL_SWORD, MOUNTAIN])
.hand(P0, &[SELL_SWORD])
.battlefield(P1, &[SILVER_KNIGHT, WHITE_KNIGHT])
.actions(&[
    ME.casts_face(SELL_SWORD, FaceIx::BACK),
    // Either player or White Knight.
    ME.deciding(DecisionKind::Target, 3),
    ME.targets(WHITE_KNIGHT),
    Resolve,
    // The black creature's damage is prevented.
    THEM.controls(WHITE_KNIGHT, 1),
    ME.has(Zone::Graveyard, SELL_SWORD, 1),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (INN, RETURNED),
    (BELUNA, CHEAPER_AND_MILLED),
    (FIREBOLT, COUNTED_FOR_DAMAGE),
    (HEARTH, COUNTED_FOR_A_COST),
    (SENTINEL, OUT_OF_EXILE),
    (GALEFANG, OWNED_IN_EXILE),
    (DREADKNIGHT, ONLY_AS_AN_ADVENTURE),
    (SELL_SWORD, OWN_COLOR),
];
