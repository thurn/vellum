//! "Put a card an opponent owns from exile into that player's graveyard" as an additional cost
//! ([`vellum_card::CostPart::process`]): whose cards pay it, where each goes, and what a
//! replacement makes of the move ([CR 601.2h]): "The player pays the total cost."
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::{names, props};

const ASSAULT: &str = names::PROCESSOR_ASSAULT;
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

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ASSAULT, PROCESSED)];
