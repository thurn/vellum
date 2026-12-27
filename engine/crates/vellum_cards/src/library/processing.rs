//! "Put a card an opponent owns from exile into that player's graveyard" as an additional cost, as
//! the cost of an ability and as an effect offers it ([`vellum_card::CostPart::process`]), and as a
//! permanent enters ([`vellum_card::EntryAction::Process`]): whose cards pay it, where each goes, and
//! what a replacement makes of the move ([CR 601.2h]): "The player pays the total cost."
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::{names, props};

const ASSAULT: &str = names::PROCESSOR_ASSAULT;
const CRUISER: &str = names::CRYPTIC_CRUISER;
const DESPOILER: &str = names::ULAMOGS_DESPOILER;
const NULLIFIER: &str = names::ULAMOGS_NULLIFIER;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const COUNTERSPELL: &str = props::INSTANT.card;
const RIP: &str = names::REST_IN_PEACE;
const MOUNTAIN: &str = names::MOUNTAIN;
const BEARS: &str = props::GREEN_CREATURE.card;
const ARTIFACT: &str = props::ARTIFACT.card;
const SCIMITAR: &str = props::EQUIPMENT.card;
const VICTIM: &str = props::VANILLA.card;
/// The third player.
const OTHER: Player = Player(P2);

/// Two Mountains and the spell in hand, with two creatures of the opponent's, so that the
/// caster chooses a target.
const READY: Scenario = Scenario::setup()
    .hand(P0, &[ASSAULT])
    .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
    .battlefield(P1, &[VICTIM, props::GREEN_WHITE_CREATURE.card]);

const PROCESSED: &[Scenario] = &[
    READY
        .titled("The one card an opponent owns in exile pays for Processor Assault")
        .exile(P1, &[BEARS])
        .actions(&[
            ME.casts(ASSAULT),
            ME.targets(VICTIM),
            // The cost is paid before anyone can respond.
            THEM.has(Zone::Exile, BEARS, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            THEM.controls(VICTIM, 0),
            THEM.has_cards(Zone::Graveyard, 2),
        ]),
    READY
        .titled("The caster chooses which exiled card pays, never one of their own")
        .exile(P0, &[SCIMITAR])
        .exile(P1, &[BEARS, ARTIFACT])
        .actions(&[
            ME.casts(ASSAULT),
            ME.targets(VICTIM),
            ME.picks(ARTIFACT),
            THEM.has(Zone::Graveyard, ARTIFACT, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Exile, SCIMITAR, 1),
            Resolve,
            THEM.controls(VICTIM, 0),
        ]),
    // "If a replacement effect will cause cards that would be put into a graveyard from anywhere to
    // be exiled instead ... The card becomes a new object and remains in exile."
    READY
        .titled("A card that Rest in Peace keeps in exile still pays")
        .interaction(&[RIP])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, RIP])
        .exile(P1, &[BEARS])
        .actions(&[
            ME.casts(ASSAULT),
            ME.targets(VICTIM),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has_cards(Zone::Graveyard, 0),
            Resolve,
            THEM.has(Zone::Exile, VICTIM, 1),
        ]),
    READY
        .titled("Any opponent's exiled card pays and goes to its own owner's graveyard")
        .seats(3)
        .exile(P1, &[BEARS])
        .exile(P2, &[ARTIFACT])
        .actions(&[
            ME.casts(ASSAULT),
            ME.targets(VICTIM),
            ME.picks(ARTIFACT),
            OTHER.has(Zone::Graveyard, ARTIFACT, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            Resolve,
            THEM.controls(VICTIM, 0),
        ]),
];

/// Cryptic Cruiser with the mana for its ability, and one creature of the opponent's beside it.
const CRUISING: Scenario = Scenario::setup()
    .battlefield(P0, &[CRUISER, ISLAND, ISLAND, ISLAND])
    .battlefield(P1, &[VICTIM]);

const ACTIVATED: &[Scenario] = &[
    CRUISING
        .titled("Cryptic Cruiser's ability puts the chosen card into its owner's graveyard")
        .exile(P0, &[SCIMITAR])
        .exile(P1, &[BEARS, ARTIFACT])
        .actions(&[
            ME.activates(CRUISER, 0),
            ME.targets(VICTIM),
            ME.picks(ARTIFACT),
            // The cost is paid before anyone can respond.
            THEM.has(Zone::Graveyard, ARTIFACT, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Exile, SCIMITAR, 1),
            Resolve,
            THEM.tapped(VICTIM, 1),
        ]),
    CRUISING
        .titled("Cryptic Cruiser's ability takes a card of any opponent")
        .seats(3)
        .exile(P1, &[BEARS])
        .exile(P2, &[ARTIFACT])
        .actions(&[
            ME.activates(CRUISER, 0),
            ME.targets(VICTIM),
            ME.picks(ARTIFACT),
            OTHER.has(Zone::Graveyard, ARTIFACT, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            Resolve,
            THEM.tapped(VICTIM, 1),
        ]),
];

/// Ulamog's Despoiler in hand with the mana for it.
const DESPOILING: Scenario = Scenario::setup()
    .hand(P0, &[DESPOILER])
    .battlefield(P0, &[ISLAND; 6]);

const ENTERED: &[Scenario] = &[
    DESPOILING
        .titled("Ulamog's Despoiler enters with four counters for two exiled cards")
        .exile(P0, &[SCIMITAR])
        .exile(P1, &[BEARS, ARTIFACT, MOUNTAIN])
        .actions(&[
            ME.casts(DESPOILER),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.picks(MOUNTAIN),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Graveyard, MOUNTAIN, 1),
            THEM.has(Zone::Exile, ARTIFACT, 1),
            ME.counters(DESPOILER, CounterKind::PlusOne, 4),
        ]),
    DESPOILING
        .titled("Ulamog's Despoiler enters without counters if its controller declines")
        .exile(P1, &[BEARS, ARTIFACT])
        .actions(&[
            ME.casts(DESPOILER),
            Resolve,
            ME.no(),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, ARTIFACT, 1),
            ME.counters(DESPOILER, CounterKind::PlusOne, 0),
        ]),
    DESPOILING
        .titled("One exiled card is too few for Ulamog's Despoiler")
        .exile(P1, &[BEARS])
        .actions(&[
            ME.casts(DESPOILER),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            ME.counters(DESPOILER, CounterKind::PlusOne, 0),
        ]),
    // "If a spell or ability requires that you put more than one exiled card into the graveyard, you
    // may choose cards owned by different opponents. Each card chosen will be put into its owner's
    // graveyard."
    DESPOILING
        .titled("Ulamog's Despoiler takes cards of two owners, each to its own graveyard")
        .seats(3)
        .exile(P1, &[BEARS])
        .exile(P2, &[ARTIFACT])
        .actions(&[
            ME.casts(DESPOILER),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Graveyard, BEARS, 1),
            OTHER.has(Zone::Graveyard, ARTIFACT, 1),
            ME.counters(DESPOILER, CounterKind::PlusOne, 4),
        ]),
    // "The card becomes a new object and remains in exile."
    DESPOILING
        .titled("Ulamog's Despoiler has its counters though Rest in Peace keeps the cards in exile")
        .interaction(&[RIP])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, RIP])
        .exile(P1, &[BEARS, ARTIFACT])
        .actions(&[
            ME.casts(DESPOILER),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, ARTIFACT, 1),
            ME.counters(DESPOILER, CounterKind::PlusOne, 4),
        ]),
];

/// The opponent has cast a creature on their own turn, and Ulamog's Nullifier answers it.
const NULLIFYING: Scenario = Scenario::setup()
    .at(3, P1, TurnStep::PrecombatMain)
    .hand(P0, &[NULLIFIER])
    .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP])
    .hand(P1, &[VICTIM])
    .battlefield(P1, &[ISLAND, ISLAND, ISLAND]);

const OFFERED: &[Scenario] = &[
    NULLIFYING
        .titled("Ulamog's Nullifier counters the spell for two exiled cards")
        .exile(P1, &[BEARS, ARTIFACT, MOUNTAIN])
        .actions(&[
            THEM.casts(VICTIM),
            ME.casts(NULLIFIER),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.picks(MOUNTAIN),
            THEM.has(Zone::Graveyard, VICTIM, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Exile, ARTIFACT, 1),
        ]),
    NULLIFYING
        .titled("Ulamog's Nullifier counters nothing if its controller declines")
        .exile(P1, &[BEARS, ARTIFACT])
        .actions(&[
            THEM.casts(VICTIM),
            ME.casts(NULLIFIER),
            Resolve,
            ME.no(),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, ARTIFACT, 1),
            THEM.controls(VICTIM, 1),
        ]),
    // With its only target gone, the ability doesn't resolve, and nothing is asked.
    NULLIFYING
        .titled("Ulamog's Nullifier takes no cards once the spell has left the stack")
        .hand(P0, &[NULLIFIER, COUNTERSPELL])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP])
        .exile(P1, &[BEARS, ARTIFACT])
        .actions(&[
            THEM.casts(VICTIM),
            ME.casts(NULLIFIER),
            Resolve,
            THEM.passes(),
            ME.casts(COUNTERSPELL),
            Resolve,
            THEM.has(Zone::Graveyard, VICTIM, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, ARTIFACT, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ASSAULT, PROCESSED),
    (CRUISER, ACTIVATED),
    (DESPOILER, ENTERED),
    (NULLIFIER, OFFERED),
];
