//! Costs that count, or remember, what was paid: X cards exiled from a graveyard, exerting the
//! source, any number of permanents sacrificed, and effects that read what was sacrificed (see
//! [CR 608.2h]): "the effect uses the object’s last known information."
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use crate::{names, props};
use vellum_card::Colors;
use vellum_card::mana::ManaColor;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

const WINTER: &str = names::WINTER_CURSED_RIDER;
const BASRI: &str = names::BASRI_TOMORROWS_CHAMPION;
const SIDESWIPE: &str = names::HELLISH_SIDESWIPE;
const LOTUS: &str = names::RADIANT_LOTUS;
const BAY: &str = names::REPURPOSING_BAY;
const BOOMMOBILE: &str = names::BOOMMOBILE;
/// A Vehicle with mana value 2.
const VEHICLE: &str = names::SKY_SKIFF;
/// "{3}, {T}: This artifact deals 1 damage to any target.", which its controller can activate
/// with the mana another player's ability gives them.
const ROD: &str = names::ROD_OF_RUIN;
const ARTIFACT: &str = props::ARTIFACT.card;
const SCIMITAR: &str = props::EQUIPMENT.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const CREATURE: &str = props::GREEN_CREATURE.card;
const THREE_THREE: &str = props::GREEN_WHITE_CREATURE.card;

/// "Exile X artifact cards from your graveyard" ([CR 107.3a]): X is announced as the ability is
/// activated, at most the artifact cards there, and it may be 0.
///
/// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
pub const EXILE_X: &[Scenario] = &[
    Scenario::new("Exiling X artifact cards gives each other nonartifact creature -X/-X")
        .battlefield(
            P0,
            &[
                WINTER,
                names::ISLAND,
                names::ISLAND,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(P0, &[ARTIFACT, SCIMITAR, THOPTER, CREATURE])
        .battlefield(P1, &[THREE_THREE, THOPTER])
        .actions(&[
            ME.activates(WINTER, 2),
            ME.x(2),
            ME.picks(THOPTER),
            ME.picks(SCIMITAR),
            ME.has_cards(Zone::Exile, 2),
            ME.has_cards(Zone::Graveyard, 2),
            Resolve,
            ME.pt(WINTER, 3, 2),
            THEM.pt(THREE_THREE, 1, 1),
            THEM.pt(THOPTER, 0, 2),
        ]),
    Scenario::new("Exiling no artifact cards is X = 0")
        .battlefield(
            P0,
            &[
                WINTER,
                names::ISLAND,
                names::ISLAND,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(P0, &[CREATURE])
        .battlefield(P1, &[THREE_THREE])
        .actions(&[
            ME.activates(WINTER, 2),
            Resolve,
            ME.tapped(WINTER, 1),
            ME.has_cards(Zone::Graveyard, 1),
            THEM.pt(THREE_THREE, 3, 3),
        ]),
];

/// "Exert Basri" as a cost ([CR 701.43a]): "To exert a permanent, you choose to have it not
/// untap during your next untap step." It untaps in the one after.
///
/// [CR 701.43a]: https://yawgatog.com/resources/magic-rules/#R70143a
pub const EXERT_COST: &[Scenario] = &[Scenario::new(
    "A permanent exerted as a cost stays tapped through its controller's next untap step",
)
.battlefield(P0, &[BASRI, names::PLAINS])
.library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
.library(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
.actions(&[
    ME.activates(BASRI, 0),
    Resolve,
    ME.controls("Cat Token", 1),
    advance_to(3, TurnStep::PrecombatMain),
    ME.tapped(BASRI, 1),
    ME.tapped(names::PLAINS, 0),
    advance_to(3, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.done_attacking(),
    advance_to(5, TurnStep::PrecombatMain),
    ME.tapped(BASRI, 0),
])];

/// "If the sacrificed permanent was a Vehicle, draw a card.", of what the spell's additional cost
/// sacrificed.
pub const SACRIFICED_KIND: &[Scenario] = &[
    Scenario::new("Sacrificing a Vehicle to the spell draws a card")
        .interaction(&[VEHICLE])
        .hand(P0, &[SIDESWIPE])
        .battlefield(P0, &[names::SWAMP, VEHICLE, CREATURE])
        .battlefield(P1, &[THREE_THREE])
        .actions(&[
            ME.casts(SIDESWIPE),
            ME.targets(THREE_THREE),
            ME.picks(VEHICLE),
            Resolve,
            THEM.has(Zone::Graveyard, THREE_THREE, 1),
            ME.has(Zone::Graveyard, VEHICLE, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Sacrificing a creature to the spell draws nothing")
        .interaction(&[VEHICLE])
        .hand(P0, &[SIDESWIPE])
        .battlefield(P0, &[names::SWAMP, VEHICLE, CREATURE])
        .battlefield(P1, &[THREE_THREE])
        .actions(&[
            ME.casts(SIDESWIPE),
            ME.targets(THREE_THREE),
            ME.picks(CREATURE),
            Resolve,
            THEM.has(Zone::Graveyard, THREE_THREE, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "Sacrifice one or more artifacts", which the effect counts, and a color its controller
/// chooses for the target player's mana.
pub const SACRIFICE_ANY_NUMBER: &[Scenario] = &[
    Scenario::new("Each of two artifacts sacrificed adds three mana of the chosen color")
        .battlefield(P0, &[LOTUS, ARTIFACT, SCIMITAR, THOPTER])
        .hand(P0, &[CREATURE])
        .actions(&[
            ME.activates(LOTUS, 0),
            ME.targets_player(ME),
            ME.picks(ARTIFACT),
            ME.picks_up_to(SCIMITAR),
            ME.done_picking(),
            ME.has_cards(Zone::Graveyard, 2),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            ME.mana(ManaColor::Green, 6),
        ]),
    Scenario::new("Three artifacts just alike can all be sacrificed")
        .battlefield(P0, &[LOTUS, SCIMITAR, SCIMITAR, SCIMITAR])
        .hand(P0, &[CREATURE])
        .actions(&[
            ME.activates(LOTUS, 0),
            ME.targets_player(ME),
            ME.picks(SCIMITAR),
            ME.picks_up_to(SCIMITAR),
            ME.picks_up_to(SCIMITAR),
            ME.done_picking(),
            ME.controls(LOTUS, 1),
            ME.has(Zone::Graveyard, SCIMITAR, 3),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            ME.mana(ManaColor::Green, 9),
        ]),
    Scenario::new("The artifact may sacrifice itself alone, and its controller chooses the color")
        .interaction(&[ROD])
        .battlefield(P0, &[LOTUS])
        .battlefield(P1, &[ROD])
        .actions(&[
            ME.activates(LOTUS, 0),
            ME.targets_player(THEM),
            ME.has_cards(Zone::Graveyard, 1),
            Resolve,
            ME.chooses_color(Colors::RED),
            THEM.mana(ManaColor::Red, 3),
            ME.mana(ManaColor::Red, 0),
        ]),
];

/// "An artifact card with mana value equal to 1 plus the sacrificed artifact's mana value": the
/// search finds that mana value and no other.
pub const SEARCH_BY_SACRIFICED: &[Scenario] =
    &[
        Scenario::new("Sacrificing an artifact with mana value 1 finds one with mana value 2")
            .interaction(&[VEHICLE])
            .battlefield(P0, &[BAY, SCIMITAR, names::ISLAND, names::ISLAND])
            .library(P0, &[SCIMITAR, VEHICLE, THOPTER, CREATURE])
            .actions(&[
                ME.activates(BAY, 0),
                Resolve,
                ME.picks_up_to(VEHICLE),
                ME.controls(VEHICLE, 1),
                ME.has(Zone::Graveyard, SCIMITAR, 1),
                ME.has_cards(Zone::Library, 3),
            ]),
    ];

/// "Spend this mana only to activate abilities.", of mana that a triggered ability adds: it pays
/// for the Vehicle's own ability, and for no spell.
pub const MANA_FOR_ABILITIES: &[Scenario] =
    &[
        Scenario::new("Mana a trigger adds to activate abilities pays for an ability and no spell")
            .hand(P0, &[BOOMMOBILE, SCIMITAR])
            .battlefield(P0, &[names::MOUNTAIN; 4])
            .battlefield(P1, &[CREATURE])
            .actions(&[
                ME.casts(BOOMMOBILE),
                Resolve,
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.activates(BOOMMOBILE, 1),
                ME.x(1),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.has(Zone::Hand, SCIMITAR, 1),
            ]),
    ];
