//! A kicker whose cost is not mana (see CR 702.33a), an equip ability that names a quality
//! (see CR 702.6c), and "the top X cards" of a library whose X is read as the ability resolves
//! (see CR 608.2h).

use vellum_card::{Castings, FaceIx};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const OFFERING: &str = names::VICIOUS_OFFERING;
const DJINN: &str = names::MAHAMOTI_DJINN;
const BLACKBLADE: &str = names::BLACKBLADE_REFORGED;
const RAGAVAN: &str = names::RAGAVAN_NIMBLE_PILFERER;
const VAULT: &str = names::MEMORIAL_VAULT;
const SIGNET: &str = names::ARCANE_SIGNET;

/// "Kicker—Sacrifice a creature" is paid as the spell is cast (CR 702.33a): the creature is
/// gone before the spell resolves, and the kicked spell gives the opponent's 5/6 -5/-5.
pub const KICKER_SACRIFICE: &[Scenario] = &[Scenario::new(
    "Vicious Offering kicked by sacrificing a creature gives a 5/6 -5/-5",
    )
    .interaction(&[DJINN])
    .hand(P0, &[OFFERING])
    .battlefield(P0, &[names::SWAMP, names::SWAMP, props::VANILLA.card])
    .battlefield(P1, &[DJINN])
    .actions(&[
        Action::Cast {
            player: P0,
            card: OFFERING,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        ME.targets(DJINN),
        ME.picks(props::VANILLA.card),
        ME.controls(props::VANILLA.card, 0),
        Resolve,
        THEM.pt(DJINN, 0, 1),
    ])];

/// "Equip legendary creature {3}" can target only a legendary creature its controller controls
/// (CR 702.6c): with Ragavan and a nonlegendary creature, it attaches to Ragavan, which gets
/// +1/+1 for each of the three lands.
pub const EQUIP_QUALITY: &[Scenario] = &[Scenario::new(
    "Blackblade Reforged's Equip legendary creature can't target a nonlegendary creature",
    )
    .interaction(&[RAGAVAN])
    .battlefield(
        P0,
        &[
            BLACKBLADE,
            RAGAVAN,
            props::VANILLA.card,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
        ],
    )
    .actions(&[
        ME.activates(BLACKBLADE, 1),
        Resolve,
        ME.pt(RAGAVAN, 5, 4),
        ME.pt(props::VANILLA.card, 2, 1),
    ])];

/// X is one plus the sacrificed artifact's mana value, read as the ability resolves: Arcane
/// Signet's 2 exiles the top three cards.
pub const TOP_X: &[Scenario] = &[Scenario::new(
    "Memorial Vault sacrificing a mana value 2 artifact exiles the top three cards",
    )
    .interaction(&[SIGNET])
    .battlefield(P0, &[VAULT, SIGNET])
    .library(
        P0,
        &[names::FOREST, names::ISLAND, names::ISLAND, names::ISLAND],
    )
    .actions(&[
        ME.activates(VAULT, 0),
        Resolve,
        ME.has_cards(Zone::Exile, 3),
        ME.has_cards(Zone::Library, 1),
    ])];
