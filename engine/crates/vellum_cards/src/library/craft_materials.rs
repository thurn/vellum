//! What a crafted permanent does with the particular cards that crafted it
//! ([CR 702.167c](https://yawgatog.com/resources/magic-rules/#R702167c)): "An ability of a
//! permanent may refer to the exiled cards used to craft it." Two materials that share a card type,
//! the type chosen among those they share, a card chosen each time an Equipment becomes attached,
//! a card taken at random, and the materials' total power and keywords.

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const EYE: &str = names::EYE_OF_OJER_TAQ;
const OBSERVATORY: &str = "Apex Observatory";
const PICK_AXE: &str = names::PALEONTOLOGISTS_PICK_AXE;
const HEADDRESS: &str = "Dinosaur Headdress";
const STALACTITE: &str = names::ORE_RICH_STALACTITE;
const CATALYST: &str = "Cosmium Catalyst";
const TETZIN: &str = names::TETZIN_GNOME_CHAMPION;
const COLOSSUS: &str = "The Golden-Gear Colossus";
const ALTAR: &str = names::ALTAR_OF_THE_WRETCHED;
const BONEMASS: &str = "Wretched Bonemass";

/// An artifact creature, 5/3.
const JUGGERNAUT: &str = names::JUGGERNAUT;
/// Another, 1/2 with flying and deathtouch.
const STRIX: &str = names::BALEFUL_STRIX;
const SOL_RING: &str = names::SOL_RING;
/// "First strike, protection from white", 2/2.
const KNIGHT: &str = names::BLACK_KNIGHT;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHOCK: &str = names::SHOCK;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const DISENCHANT: &str = names::DISENCHANT;
const FODDER: &str = names::DRAGON_FODDER;
const GOBLIN: &str = "Goblin Token";
/// "Put target face-up exiled card into its owner's graveyard."
const PULL: &str = names::PULL_FROM_ETERNITY;
/// "Return target permanent to its owner's hand."
const BOOMERANG: &str = names::BOOMERANG;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 3/1 with flying.
const FLIER: &str = props::FLIER.card;

const fn cast_free(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    }
}

const fn may_cast(player: vellum_engine::Seat, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player,
        zone: Zone::Hand,
        card,
        available,
    })
}

/// Turn 1, with libraries that last a few turns.
const BASE: Scenario = Scenario::new("craft materials")
    .at(1, P0, TurnStep::PrecombatMain)
    .library(P0, &[ISLAND; 6])
    .library(P1, &[ISLAND; 6]);

/// "Craft with two that share a card type" and "choose a card type shared among two exiled cards
/// used to craft it. {T}: The next spell you cast this turn of the chosen type can be cast without
/// paying its mana cost."
pub const SHARED_TYPE: &[Scenario] = &[
    // The Juggernaut shares a type with the Bears and one with the Sol Ring, which share none with
    // each other. The instant shares its type with nothing, and one land stands for them all.
    BASE.titled("Eye of Ojer Taq crafts with a permanent and a card that share a card type")
        .interaction(&[JUGGERNAUT, SOL_RING, BOLT, GIANT])
        .battlefield(
            P0,
            &[
                EYE, JUGGERNAUT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .graveyard(P0, &[BEARS, SOL_RING, BOLT])
        .hand(P0, &[GIANT, GIANT])
        .actions(&[
            ME.activates(EYE, 1),
            ME.deciding(DecisionKind::ChooseObject, 4),
            ME.picks(JUGGERNAUT),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(BEARS),
            Resolve,
            ME.tapped(OBSERVATORY, 1),
            ME.has(Zone::Exile, JUGGERNAUT, 1),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, SOL_RING, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(OBSERVATORY, 2),
            Resolve,
            cast_free(GIANT),
            Resolve,
            ME.controls(GIANT, 1),
            ME.tapped(MOUNTAIN, 0),
        ]),
    // Both types are shared, so the player chooses. A creature spell is not of the chosen type and
    // leaves the offer, and the first artifact spell takes it.
    BASE.titled("Apex Observatory chooses one of two card types that its materials share")
        .interaction(&[JUGGERNAUT, STRIX, SOL_RING])
        .battlefield(P0, &[EYE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[JUGGERNAUT, STRIX])
        .hand(P0, &[SOL_RING, SOL_RING, BEARS])
        .actions(&[
            ME.activates(EYE, 1),
            ME.picks(JUGGERNAUT),
            Resolve,
            ME.chooses_named("Artifact"),
            stack(0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(OBSERVATORY, 2),
            Resolve,
            may_cast(P0, BEARS, false),
            cast_free(SOL_RING),
            Resolve,
            ME.controls(SOL_RING, 1),
        ]),
    // "Because they aren't cards and won't stay in exile, any abilities that refer to what you “used
    // to craft” the back faces won't refer to anything."
    BASE.titled("Apex Observatory chooses no type where one of its two materials was a token")
        .interaction(&[FODDER])
        .battlefield(
            P0,
            &[
                EYE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .graveyard(P0, &[BEARS])
        .hand(P0, &[FODDER, BEARS])
        .actions(&[
            ME.casts(FODDER),
            Resolve,
            ME.activates(EYE, 1),
            ME.picks(GOBLIN),
            ME.picks(BEARS),
            Resolve,
            ME.controls(OBSERVATORY, 1),
            ME.controls(GOBLIN, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(OBSERVATORY, 2),
            Resolve,
            may_cast(P0, BEARS, false),
        ]),
    // Its ability uses the type that it had chosen as it last existed on the battlefield.
    BASE.titled("Apex Observatory offers a free spell after it was destroyed in response")
        .interaction(&[DISENCHANT, GIANT])
        .battlefield(P0, &[EYE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[PLAINS, PLAINS])
        .graveyard(P0, &[BEARS, FLIER])
        .hand(P0, &[GIANT])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.activates(EYE, 1),
            ME.picks(BEARS),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(OBSERVATORY, 2),
            THEM.casts(DISENCHANT),
            Resolve,
            ME.controls(OBSERVATORY, 0),
            // Nobody can respond any more, so the ability has resolved too.
            stack(0),
            cast_free(GIANT),
            Resolve,
            ME.controls(GIANT, 1),
        ]),
];

/// The Headdress, crafted with a 3/1 flier and a 5/3 artifact creature, and two creatures to equip.
const EQUIPS: Scenario = BASE
    .permanents(
        P0,
        &[
            Permanent::new(PICK_AXE)
                .transformed()
                .exiled_with(&[FLIER, JUGGERNAUT]),
            Permanent::new(BEARS),
            Permanent::new(GIANT),
        ],
    )
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS]);

/// "As this Equipment becomes attached to a creature, choose an exiled creature card used to craft
/// this Equipment. Equipped creature is a copy of the last chosen card."
pub const CHOSEN_AS_ATTACHED: &[Scenario] = &[
    // "Each time Dinosaur Headdress becomes attached to a creature, you choose one of the exiled
    // creature cards used to craft it."
    BASE.titled("Dinosaur Headdress copies the card chosen the last time it became attached")
        .interaction(&[JUGGERNAUT, GIANT])
        .battlefield(
            P0,
            &[
                PICK_AXE, JUGGERNAUT, BEARS, GIANT, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ISLAND,
            ],
        )
        .graveyard(P0, &[FLIER])
        .actions(&[
            ME.activates(PICK_AXE, 2),
            ME.picks(JUGGERNAUT),
            ME.picks_up_to(FLIER),
            ME.done_picking(),
            Resolve,
            ME.targets(BEARS),
            stack(1),
            Resolve,
            ME.picks(FLIER),
            stack(0),
            ME.controls(BEARS, 0),
            ME.pt(FLIER, 3, 1),
            ME.activates(HEADDRESS, 3),
            ME.targets(GIANT),
            Resolve,
            ME.picks(JUGGERNAUT),
            // The Bears are themselves again, and the Giant is the artifact creature.
            ME.controls(FLIER, 0),
            ME.pt(BEARS, 2, 2),
            ME.controls(GIANT, 0),
            ME.pt(JUGGERNAUT, 5, 3),
        ]),
    // With one card left there is one to choose, and with none the last chosen stays the last.
    EQUIPS
        .titled("Dinosaur Headdress still copies its last chosen card once that has left exile")
        .interaction(&[JUGGERNAUT, GIANT, PULL])
        .hand(P0, &[PULL, PULL])
        .actions(&[
            ME.activates(HEADDRESS, 3),
            ME.targets(BEARS),
            Resolve,
            ME.picks(FLIER),
            ME.pt(FLIER, 3, 1),
            ME.casts(PULL),
            ME.targets(FLIER),
            Resolve,
            ME.has(Zone::Graveyard, FLIER, 1),
            ME.pt(FLIER, 3, 1),
            ME.activates(HEADDRESS, 3),
            ME.targets(GIANT),
            Resolve,
            ME.pt(BEARS, 2, 2),
            ME.pt(JUGGERNAUT, 5, 3),
        ]),
    EQUIPS
        .titled("A creature is itself again once Dinosaur Headdress leaves the battlefield")
        .interaction(&[JUGGERNAUT, GIANT, BOOMERANG])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.activates(HEADDRESS, 3),
            ME.targets(BEARS),
            Resolve,
            ME.picks(JUGGERNAUT),
            ME.pt(JUGGERNAUT, 5, 3),
            ME.passes(),
            THEM.casts(BOOMERANG),
            THEM.targets(HEADDRESS),
            ME.has(Zone::Hand, PICK_AXE, 1),
            ME.controls(JUGGERNAUT, 0),
            ME.pt(BEARS, 2, 2),
        ]),
    // The static ability is the back face's, and the Equipment is the same object throughout, so
    // the card stays the last chosen while the front face is up.
    EQUIPS
        .titled("Dinosaur Headdress copies its last chosen card again once it transforms back")
        .interaction(&[JUGGERNAUT, TETZIN])
        .permanents(
            P0,
            &[
                Permanent::new(PICK_AXE)
                    .transformed()
                    .exiled_with(&[FLIER, JUGGERNAUT]),
                Permanent::new(BEARS),
                Permanent::new(TETZIN).transformed(),
            ],
        )
        .actions(&[
            ME.activates(HEADDRESS, 3),
            ME.targets(BEARS),
            Resolve,
            ME.picks(FLIER),
            ME.controls(FLIER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COLOSSUS),
            ME.done_attacking(),
            ME.target_count(1),
            Resolve,
            ME.controls(PICK_AXE, 1),
            ME.controls(FLIER, 0),
            ME.pt(BEARS, 2, 2),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COLOSSUS),
            ME.done_attacking(),
            ME.target_count(1),
            Resolve,
            ME.controls(HEADDRESS, 1),
            ME.controls(BEARS, 0),
            ME.pt(FLIER, 3, 1),
        ]),
];

/// "Choose an exiled card used to craft this artifact at random. You may cast that card without
/// paying its mana cost."
pub const TAKEN_AT_RANDOM: &[Scenario] = &[
    // Only the cards still in exile are chosen among, and a card cast is gone from them.
    BASE.titled("Cosmium Catalyst casts the one card left of those that crafted it")
        .interaction(&[BOLT, SHOCK, PULL])
        .permanents(
            P0,
            &[Permanent::new(STALACTITE)
                .transformed()
                .exiled_with(&[BOLT, SHOCK])],
        )
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, PLAINS])
        .hand(P0, &[PULL])
        .actions(&[
            ME.casts(PULL),
            ME.targets(SHOCK),
            Resolve,
            ME.activates(CATALYST, 0),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Graveyard, BOLT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(CATALYST, 0),
            Resolve,
            stack(0),
            THEM.life(17),
        ]),
    BASE.titled("Cosmium Catalyst's controller may leave the card in exile")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[Permanent::new(STALACTITE)
                .transformed()
                .exiled_with(&[BOLT])],
        )
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(CATALYST, 0),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            stack(0),
            ME.has(Zone::Exile, BOLT, 1),
            THEM.life(20),
        ]),
];

/// "Wretched Bonemass's power and toughness are each equal to the total power of the exiled cards
/// used to craft it", and the keywords it takes from them, protection among them.
pub const POWER_AND_KEYWORDS: &[Scenario] = &[
    BASE.titled("Wretched Bonemass has its materials' total power and their keywords")
        .interaction(&[KNIGHT, SWORDS, SHOCK, PULL])
        .battlefield(P0, &[ALTAR, KNIGHT, SWAMP, SWAMP, SWAMP, SWAMP, PLAINS])
        .graveyard(P0, &[FLIER])
        .hand(P0, &[PULL])
        // The other player can always cast the Shock, so they are asked with either spell in hand.
        .battlefield(P1, &[PLAINS, MOUNTAIN])
        .hand(P1, &[SWORDS, SHOCK])
        .actions(&[
            ME.activates(ALTAR, 1),
            ME.picks(KNIGHT),
            ME.picks_up_to(FLIER),
            Resolve,
            ME.pt(BONEMASS, 5, 5),
            ME.casts(PULL),
            ME.targets(KNIGHT),
            may_cast(P1, SWORDS, false),
            THEM.passes(),
            // Without the Knight it has no protection, and only the flier's power.
            ME.pt(BONEMASS, 3, 3),
            may_cast(P1, SWORDS, true),
        ]),
    // Its power is set to -1 (see CR 107.1b), so +1/+1 makes its toughness 0. Were a total below
    // zero read as zero, it would live as a 1/1.
    BASE.titled("Wretched Bonemass crafted with negative power dies under Glorious Anthem")
        .interaction(&[names::CHAR_RUMBLER, names::GLORIOUS_ANTHEM])
        .battlefield(
            P0,
            &[ALTAR, names::GLORIOUS_ANTHEM, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .graveyard(P0, &[names::CHAR_RUMBLER])
        .actions(&[
            ME.activates(ALTAR, 1),
            Resolve,
            ME.controls(BONEMASS, 0),
            ME.has(Zone::Graveyard, ALTAR, 1),
        ]),
];

/// "Whenever Tetzin or another double-faced artifact you control enters", with three players.
pub const DOUBLE_FACED: &[Scenario] = &[
    BASE.titled("Tetzin's controller may leave the milled artifact in the graveyard")
        .interaction(&[SOL_RING, PICK_AXE])
        .battlefield(P0, &[TETZIN, ISLAND, ISLAND])
        .hand(P0, &[PICK_AXE])
        .library(P0, &[SOL_RING, BEARS, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(PICK_AXE),
            Resolve,
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, SOL_RING, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Tetzin triggers on your double-faced artifacts and no other's")
        .seats(3)
        .interaction(&[
            SOL_RING,
            PICK_AXE,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .permanents(P0, &[Permanent::new(TETZIN).tapped()])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[SOL_RING, PICK_AXE])
        .hand(P1, &[PICK_AXE])
        .library(P0, &[BEARS, SOL_RING, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 6])
        .library(P2, &[ISLAND; 6])
        .actions(&[
            ME.casts(SOL_RING),
            Resolve,
            stack(0),
            ME.casts(PICK_AXE),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, SOL_RING, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(PICK_AXE),
            Resolve,
            stack(0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EYE, SHARED_TYPE),
    (PICK_AXE, CHOSEN_AS_ATTACHED),
    (STALACTITE, TAKEN_AT_RANDOM),
    (ALTAR, POWER_AND_KEYWORDS),
    (TETZIN, DOUBLE_FACED),
];
