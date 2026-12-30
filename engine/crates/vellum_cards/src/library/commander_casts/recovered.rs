//! What a card does with its controller's commanders wherever they are: Campfire returns those in the
//! command zone and in the graveyard to hand, Geode Golem lets one be cast for its commander tax
//! alone ([CR 903.8]), and the flashback cost of Visions of Glory is reduced by the greatest mana
//! value of those on the battlefield or in the command zone
//! ([`vellum_card::SpellCost::LessByForKind`]).
//!
//! [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038

use vellum_card::{Castings, FaceIx, TurnStep};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{GameFormat, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

pub(super) const CAMPFIRE: &str = names::CAMPFIRE;
pub(super) const GOLEM: &str = names::GEODE_GOLEM;
pub(super) const VISIONS: &str = names::VISIONS_OF_GLORY;

/// A commander with a mana value of 3, and the Background that leads the deck with it, with a mana
/// value of 6.
const GUT: &str = names::GUT_TRUE_SOUL_ZEALOT;
const RAISED: &str = names::RAISED_BY_GIANTS;
/// The commanders of the other two players.
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const BOLT: &str = names::LIGHTNING_BOLT;
const OFFERING: &str = names::HARMLESS_OFFERING;

const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const VANILLA: &str = props::VANILLA.card;
const HUMAN: &str = "Human Token";

/// P0's turn in a Commander game of three, with cards to draw for everyone.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .interaction(&[GUT, RAISED, URZA, REKI])
    .command_zone(P1, &[URZA])
    .command_zone(P2, &[REKI])
    .library(P0, &[PLAINS; 4])
    .library(P1, &[ISLAND; 4])
    .library(P2, &[ISLAND; 4]);

const FLASHBACK: Action = Action::Cast {
    player: P0,
    card: VISIONS,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// "This spell costs {X} less to cast this way, where X is the greatest mana value of a commander you
/// own on the battlefield or in the command zone."
pub(super) const REDUCED: &[Scenario] = &[
    POD.titled("Visions of Glory's flashback costs less by the greater of two commanders")
        .command_zone(P0, &[GUT, RAISED])
        .graveyard(P0, &[VISIONS])
        .battlefield(
            P0,
            &[VANILLA, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .actions(&[
            FLASHBACK,
            ME.tapped(PLAINS, 4),
            Resolve,
            ME.controls(HUMAN, 1),
            ME.has(Zone::Exile, VISIONS, 1),
        ]),
    POD.titled("Visions of Glory costs its whole mana cost when it is cast from a hand")
        .command_zone(P0, &[GUT, RAISED])
        .hand(P0, &[VISIONS])
        .battlefield(
            P0,
            &[VANILLA, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .actions(&[ME.casts(VISIONS), ME.tapped(PLAINS, 5), Resolve]),
    POD.titled("Visions of Glory counts a commander its caster owns and another player controls")
        .interaction(&[GUT, URZA, REKI, OFFERING])
        .commander(P0, GUT)
        .hand(P0, &[OFFERING])
        .graveyard(P0, &[VISIONS])
        .battlefield(
            P0,
            &[
                GUT, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS, PLAINS,
            ],
        )
        .actions(&[
            ME.casts(OFFERING),
            ME.targets_player(THEM),
            ME.targets(GUT),
            Resolve,
            THEM.controls(GUT, 1),
            FLASHBACK,
            ME.tapped(PLAINS, 7),
        ]),
    POD.titled("Visions of Glory does not count a commander in a graveyard or an opponent's")
        .interaction(&[GUT, URZA, REKI, BOLT])
        .commander(P0, GUT)
        .hand(P0, &[BOLT])
        .graveyard(P0, &[VISIONS])
        .battlefield(
            P0,
            &[
                GUT, MOUNTAIN, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS, PLAINS, PLAINS,
            ],
        )
        .actions(&[
            // It dies, and its owner leaves it in the graveyard (see CR 903.9a).
            ME.casts(BOLT),
            ME.targets(GUT),
            Resolve,
            ME.no(),
            FLASHBACK,
            ME.tapped(PLAINS, 10),
        ]),
];

/// "Put all commanders you own from the command zone and from your graveyard into your hand. Then
/// shuffle your graveyard into your library." The owner of each commander may leave it in the
/// command zone, or put it there, instead (see CR 903.9b).
pub(super) const RECOVERED: &[Scenario] = &[
    POD.titled("Campfire returns one commander from each zone before it shuffles the rest")
        .interaction(&[GUT, RAISED, URZA, REKI, BOLT])
        .commander(P0, GUT)
        .command_zone(P0, &[RAISED])
        .hand(P0, &[BOLT])
        .graveyard(P0, &[VANILLA])
        .battlefield(P0, &[GUT, CAMPFIRE, MOUNTAIN, PLAINS, PLAINS])
        .actions(&[
            // It dies, and its owner leaves it in the graveyard (see CR 903.9a).
            ME.casts(BOLT),
            ME.targets(GUT),
            Resolve,
            ME.no(),
            ME.activates(CAMPFIRE, 1),
            ME.has(Zone::Exile, CAMPFIRE, 1),
            Resolve,
            ME.no(),
            ME.no(),
            ME.has(Zone::Hand, GUT, 1),
            ME.has(Zone::Hand, RAISED, 1),
            ME.has_cards(Zone::Hand, 2),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Library, 6),
            THEM.has(Zone::Command, URZA, 1),
        ]),
    POD.titled("Campfire's controller may put their commander in the command zone instead")
        .interaction(&[GUT, URZA, REKI, BOLT])
        .commander(P0, GUT)
        .hand(P0, &[BOLT])
        .graveyard(P0, &[VANILLA])
        .battlefield(P0, &[GUT, CAMPFIRE, MOUNTAIN, PLAINS, PLAINS])
        .actions(&[
            // It dies, and its owner leaves it in the graveyard (see CR 903.9a).
            ME.casts(BOLT),
            ME.targets(GUT),
            Resolve,
            ME.no(),
            ME.activates(CAMPFIRE, 1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Command, GUT, 1),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Library, 6),
        ]),
];

/// "You may cast your commander from the command zone without paying its mana cost. (You still pay
/// any additional costs.)" The commander tax is one of those, as a ruling says: "If the card has any
/// mandatory additional costs, such as the commander tax, those must be paid to cast the card."
pub(super) const CAST_FREE: &[Scenario] = &[
    POD.titled("Geode Golem casts one of two commanders for no mana")
        .command_zone(P0, &[GUT, RAISED])
        .battlefield(P0, &[GOLEM])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GOLEM),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, RAISED),
            stack(1),
            Resolve,
            THEM.life(35),
            ME.controls(RAISED, 1),
            ME.has(Zone::Command, GUT, 1),
        ]),
    POD.titled("Geode Golem's free cast of a commander still costs its tax")
        .interaction(&[GUT, URZA, REKI])
        .command_zone(P0, &[GUT])
        .commander_casts(P0, 2)
        .battlefield(P0, &[GOLEM, FOREST, FOREST, FOREST, FOREST, FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GOLEM),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, GUT),
            ME.tapped(FOREST, 4),
            Resolve,
            ME.controls(GUT, 1),
        ]),
    // One untapped land can't pay the tax of {2}, so nothing is offered.
    POD.titled("Geode Golem offers no commander whose tax can't be paid")
        .interaction(&[GUT, URZA, REKI])
        .command_zone(P0, &[GUT])
        .commander_casts(P0, 1)
        .battlefield(P0, &[MOUNTAIN])
        .permanents(P0, &[Permanent::new(GOLEM)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GOLEM),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            stack(0),
            ME.has(Zone::Command, GUT, 1),
            ME.tapped(MOUNTAIN, 0),
        ]),
];
