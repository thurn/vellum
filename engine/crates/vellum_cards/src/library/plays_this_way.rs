//! What one permanent does with the cards it exiled, or with a card played under its own permission:
//! an Equipment spell cast from the top of a library that gains an ability (Galea, Kindler of Hope),
//! one exiled card for each player's own turn, whose play exiles another (Share the Spoils), and a
//! spell exiled as it resolves for the same permanent's other ability to cast (Rod of Absorption). And
//! the one next spell that an effect lets be cast as though it had flash and gives counters for its mana
//! value (Ride the Avalanche). A
//! permanent that has left has none of it for a new object ([CR 400.7]).
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const GALEA: &str = names::GALEA_KINDLER_OF_HOPE;
const SHARE: &str = names::SHARE_THE_SPOILS;
const ROD: &str = names::ROD_OF_ABSORPTION;
const RIDE: &str = names::RIDE_THE_AVALANCHE;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const DISENCHANT: &str = names::DISENCHANT;
const EQUIPMENT: &str = props::EQUIPMENT.card;
const AURA: &str = names::HOLY_STRENGTH;
const BEAR: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;

const MAIN: TurnStep = TurnStep::PrecombatMain;

/// Whether `player` is offered a cast of `card` from `zone`.
const fn castable(player: Player, zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone,
        card,
        available,
    })
}

/// Player 0 has Galea and six Plains, and an Equipment on top of their library.
const GUIDED: Scenario = Scenario::new("guided")
    .battlefield(P0, &[GALEA, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
    .hand(P0, &[props::COLORLESS_CREATURE.card])
    .library(P0, &[EQUIPMENT, PLAINS, PLAINS])
    .library(P1, &[ISLAND; 3]);

const FROM_THE_TOP: &[Scenario] = &[
    GUIDED
        .titled("An Equipment spell cast from the top with Galea attaches itself as it enters")
        .actions(&[
            ME.casts(EQUIPMENT),
            // The ability that Galea gives the spell is a triggered one, above it.
            stack(2),
            Resolve,
            Resolve,
            stack(1),
            Resolve,
            ME.pt(GALEA, 5, 5),
        ]),
    GUIDED
        .titled("An Equipment spell cast from a hand gains nothing from Galea")
        .hand(P0, &[EQUIPMENT, props::COLORLESS_CREATURE.card])
        .library(P0, &[PLAINS; 3])
        .actions(&[
            ME.casts(EQUIPMENT),
            stack(1),
            Resolve,
            stack(0),
            ME.pt(GALEA, 4, 4),
        ]),
    GUIDED
        .titled("An Aura spell cast from the top with Galea gains nothing")
        .interaction(&[AURA])
        .library(P0, &[AURA, PLAINS, PLAINS])
        .actions(&[
            ME.casts(AURA),
            stack(1),
            Resolve,
            stack(0),
            ME.pt(GALEA, 5, 6),
        ]),
    GUIDED
        .titled("Galea lets nobody cast another artifact or a creature from the top")
        .library(P0, &[props::COLORLESS_CREATURE.card, PLAINS, PLAINS])
        .actions(&[castable(
            ME,
            Zone::Library,
            props::COLORLESS_CREATURE.card,
            false,
        )]),
    GUIDED
        .titled("Galea's Equipment stays unattached if its target leaves")
        .interaction(&[BOLT])
        .battlefield(P0, &[GALEA, ELK, PLAINS, PLAINS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(EQUIPMENT),
            Resolve,
            Resolve,
            ME.targets(ELK),
            THEM.casts(BOLT),
            THEM.targets(ELK),
            Resolve,
            ME.controls(EQUIPMENT, 1),
            ME.pt(GALEA, 4, 4),
        ]),
    GUIDED
        .titled("The ability that Galea gave a spell stays when Galea has left")
        .interaction(&[names::SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[GALEA, ELK, PLAINS, PLAINS])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[names::SWORDS_TO_PLOWSHARES])
        .actions(&[
            ME.casts(EQUIPMENT),
            Resolve,
            ME.passes(),
            THEM.casts(names::SWORDS_TO_PLOWSHARES),
            THEM.targets(GALEA),
            Resolve,
            ME.controls(GALEA, 0),
            Resolve,
            ME.pt(ELK, 3, 2),
        ]),
];

/// Player 1's Share the Spoils has exiled a creature of player 1's, a sorcery and a Forest, and
/// player 0 has only Swamps.
const SPOILS: Scenario = Scenario::new("spoils")
    .interaction(&[DIVINATION])
    .battlefield(P0, &[SWAMP; 6])
    .permanents(
        P1,
        &[Permanent::new(SHARE).exiled_with(&[BEAR, DIVINATION, FOREST])],
    )
    .hand(P0, &[props::COLORLESS_CREATURE.card])
    .library(P0, &[ELK, SWAMP, SWAMP, SWAMP, SWAMP])
    .library(P1, &[ISLAND; 5]);

const SHARED: &[Scenario] = &[
    Scenario::new("Share the Spoils exiles the top card of each library as it enters")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHARE])
        .library(P0, &[ELK, MOUNTAIN])
        .library(P1, &[BEAR, ISLAND])
        .actions(&[
            ME.casts(SHARE),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Exile, ELK, 1),
            THEM.has(Zone::Exile, BEAR, 1),
        ]),
    SPOILS
        .titled("A spell cast with Share the Spoils exiles the top card of its caster's library")
        .actions(&[
            // Only Swamps pay for the green spell.
            ME.casts(BEAR),
            stack(2),
            // The next card is exiled before the spell resolves.
            Resolve,
            ME.has(Zone::Exile, ELK, 1),
            THEM.has_cards(Zone::Library, 5),
            Resolve,
            ME.controls(BEAR, 1),
            // One land or one spell, not one of each.
            castable(ME, Zone::Exile, DIVINATION, false),
            castable(ME, Zone::Exile, ELK, false),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    SPOILS
        .titled("A land played with Share the Spoils uses the turn's play and exiles another card")
        .actions(&[
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Exile, ELK, 1),
            castable(ME, Zone::Exile, BEAR, false),
        ]),
    SPOILS
        .titled("Share the Spoils gives no land play beyond the turn's own")
        .hand(P0, &[SWAMP])
        .actions(&[
            // Pass, Bear, Divination, the Forest and the Swamp in hand.
            ME.deciding(DecisionKind::Priority, 5),
            ME.plays(SWAMP),
            // Pass, Bear and Divination.
            ME.deciding(DecisionKind::Priority, 3),
            ME.casts(BEAR),
        ]),
    SPOILS
        .titled("Each player plays with Share the Spoils on their own turn alone")
        .battlefield(P1, &[MOUNTAIN; 4])
        .hand(P1, &[props::COLORLESS_CREATURE.card])
        .actions(&[
            ME.casts(BEAR),
            Resolve,
            Resolve,
            advance_to(2, MAIN),
            castable(THEM, Zone::Exile, ELK, true),
            THEM.casts(DIVINATION),
            stack(2),
            Resolve,
            THEM.has(Zone::Exile, ISLAND, 1),
        ]),
    SPOILS
        .titled("A countered spell has used the play of Share the Spoils")
        .interaction(&[DIVINATION])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BEAR),
            THEM.casts(COUNTERSPELL),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            ME.has(Zone::Exile, ELK, 1),
            castable(ME, Zone::Exile, DIVINATION, false),
        ]),
    SPOILS
        .titled("Two Share the Spoils each let a player play one of the cards that they exiled")
        .permanents(
            P1,
            &[
                Permanent::new(SHARE).exiled_with(&[BEAR]),
                Permanent::new(SHARE).exiled_with(&[DIVINATION]),
            ],
        )
        .actions(&[
            ME.casts(BEAR),
            // One of the two exiles a card.
            stack(2),
            Resolve,
            Resolve,
            castable(ME, Zone::Exile, ELK, false),
            castable(ME, Zone::Exile, DIVINATION, true),
        ]),
    SPOILS
        .titled("Nobody plays what a Share the Spoils that has left exiled")
        .interaction(&[DIVINATION, DISENCHANT])
        .battlefield(P0, &[PLAINS; 6])
        .hand(P0, &[DISENCHANT, props::COLORLESS_CREATURE.card])
        .actions(&[
            castable(ME, Zone::Exile, BEAR, true),
            ME.casts(DISENCHANT),
            Resolve,
            castable(ME, Zone::Exile, BEAR, false),
        ]),
];

const SHARED_OF_THREE: &[Scenario] = &[POD
    .titled("Share the Spoils exiles a card from each library when an opponent loses")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[SHARE])
    .library(P0, &[ELK, MOUNTAIN, MOUNTAIN])
    .library(P1, &[ISLAND; 4])
    .library(P2, &[BEAR, FOREST, FOREST])
    .actions(&[
        Action::Concede { player: P1 },
        stack(1),
        Resolve,
        Player(P0).has(Zone::Exile, ELK, 1),
        Player(P2).has(Zone::Exile, BEAR, 1),
    ])];

/// Player 0 has Rod of Absorption, the mana for one spell and an activation, and instants.
const ABSORBS: Scenario = Scenario::new("absorbs")
    .interaction(&[BOLT])
    .battlefield(P0, &[ROD, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND])
    .library(P0, &[ISLAND; 6])
    .battlefield(P1, &[MOUNTAIN, ISLAND, ISLAND])
    .library(P1, &[ISLAND; 6]);

const ABSORBED: &[Scenario] = &[
    ABSORBS
        .titled("Rod of Absorption exiles any player's instant as it resolves")
        .hand(P0, &[BOLT])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, BOLT, 1),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, BOLT, 1),
        ]),
    ABSORBS
        .titled("Rod of Absorption doesn't exile a countered spell")
        .hand(P0, &[BOLT])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, BOLT, 1),
            THEM.has(Zone::Exile, COUNTERSPELL, 1),
        ]),
    ABSORBS
        .titled("The spells cast with Rod of Absorption share one X")
        .interaction(&[BOLT, DIVINATION])
        .permanents(
            P0,
            &[Permanent::new(ROD).exiled_with(&[BOLT, DIVINATION, BOLT])],
        )
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ROD, 1),
            ME.x(3),
            ME.controls(ROD, 0),
            Resolve,
            // Neither Lightning Bolt leaves room for the Divination.
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.has(Zone::Exile, DIVINATION, 1),
            Resolve,
            Resolve,
            THEM.life(14),
            // The Rod has left, so the spells it cast go to the graveyard.
            ME.has(Zone::Graveyard, BOLT, 2),
        ]),
    ABSORBS
        .titled("Rod of Absorption with X 0 casts nothing that costs mana")
        .permanents(P0, &[Permanent::new(ROD).exiled_with(&[BOLT])])
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[COUNTERSPELL])
        .actions(&[
            ME.activates(ROD, 1),
            ME.x(0),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            stack(0),
        ]),
    ABSORBS
        .titled("A spell's controller chooses which of two Rods of Absorption exiles it")
        .battlefield(P1, &[ROD])
        .hand(P0, &[BOLT])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.answers(DecisionKind::ChooseObject, Pick::Card { card: ROD }),
            ME.has(Zone::Exile, BOLT, 1),
        ]),
    ABSORBS
        .titled("A spell is exiled even if Rod of Absorption has left by then")
        .interaction(&[BOLT, DISENCHANT])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P0, &[BOLT])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            THEM.casts(DISENCHANT),
            // The Disenchant, which the Rod's own ability marked too.
            Resolve,
            Resolve,
            ME.controls(ROD, 0),
            THEM.has(Zone::Exile, DISENCHANT, 1),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
        ]),
];

/// Player 0 can cast Ride the Avalanche on player 1's turn and then a 2/1 creature for {1}{U}.
const AVALANCHE: Scenario = Scenario::new("avalanche")
    .at(2, P1, MAIN)
    .battlefield(P0, &[BEAR, FOREST, ISLAND, ISLAND, ISLAND, ISLAND])
    .hand(P0, &[RIDE, ELK, props::COLORLESS_CREATURE.card])
    .library(P0, &[ISLAND; 3])
    .battlefield(P1, &[ISLAND, ISLAND])
    .hand(P1, &[props::COLORLESS_CREATURE.card, COUNTERSPELL])
    .library(P1, &[ISLAND; 3]);

const RIDDEN: &[Scenario] = &[
    AVALANCHE
        .titled("The next spell after Ride the Avalanche has flash and gives its mana value")
        .actions(&[
            THEM.passes(),
            castable(ME, Zone::Hand, ELK, false),
            ME.casts(RIDE),
            Resolve,
            THEM.passes(),
            ME.casts(ELK),
            ME.target_count(1),
            stack(2),
            // The counters come before the creature.
            Resolve,
            ME.pt(BEAR, 4, 4),
            Resolve,
            ME.controls(ELK, 1),
        ]),
    AVALANCHE
        .titled("Ride the Avalanche may put its counters on nothing")
        .actions(&[
            THEM.passes(),
            ME.casts(RIDE),
            Resolve,
            THEM.passes(),
            ME.casts(ELK),
            ME.target_count(0),
            Resolve,
            Resolve,
            ME.pt(BEAR, 2, 2),
            ME.controls(ELK, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GALEA, FROM_THE_TOP),
    (SHARE, SHARED),
    (SHARE, SHARED_OF_THREE),
    (ROD, ABSORBED),
    (RIDE, RIDDEN),
];
