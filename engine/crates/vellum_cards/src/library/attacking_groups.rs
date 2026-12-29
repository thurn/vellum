//! What a declaration of attackers does to each player it is against ([CR 508.1b]): how many players
//! are being attacked, which creatures attack one opponent or their planeswalkers, a target that is
//! attacking the player an ability is about, and a creature that can't attack a player twice in a
//! turn ([CR 508.1c]). Also a static ability that counts the opponents at less than half their
//! starting life total. Three seats tell the players apart.
//!
//! [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const WHITE: &str = names::APOTHECARY_WHITE;
const STRANDCATCHER: &str = names::DIMIR_STRANDCATCHER;
const MENTOR: &str = names::ORDRUUN_MENTOR;
const SKYGUARD: &str = names::SUPPRESSOR_SKYGUARD;
const WARMONGER: &str = names::FRONTIER_WARMONGER;
const RAZER: &str = names::PORT_RAZER;
const ANYA: &str = names::ANYA_MERCILESS_ANGEL;

/// A 2/2, a 2/1 and a planeswalker with loyalty 3.
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const WALKER: &str = props::PLANESWALKER.card;
/// A 3/3.
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Mill two cards, then draw a card." {U}.
const MILL: &str = names::MENTAL_NOTE;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOOD: &str = "Food Token";
const THIRD: Player = Player(P2);

/// `attacker` sends the creature it has just declared at `defender`.
const fn at(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// The same, in a duel, for the one defending player.
const AT_THE_DEFENDER: Action = ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer);

/// "You create a Food token for each player being attacked."
const FOODS: &[Scenario] = &[
    Scenario::new("Apothecary White makes one Food for each of two players attacked")
        .seats(3)
        .battlefield(P0, &[WHITE, BEARS, ELK, GIANT])
        .actions(&[
            ME.attacks_with(BEARS),
            at(ME, THEM),
            ME.attacks_with(ELK),
            at(ME, THEM),
            ME.attacks_with(GIANT),
            at(ME, THIRD),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.controls(FOOD, 2),
        ]),
    Scenario::new("Apothecary White makes no Food for an attack on a planeswalker alone")
        .battlefield(P0, &[WHITE, BEARS])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.attacks_with(BEARS),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.controls(FOOD, 0),
        ]),
    // "Being attacked" is asked as the ability resolves (see CR 608.2h).
    Scenario::new("Apothecary White makes no Food once the only attacker has died")
        .interaction(&[BOLT])
        .battlefield(P0, &[WHITE, BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            stack(1),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::EndOfCombat),
            ME.controls(FOOD, 0),
        ]),
];

/// "Surveil X, where X is the number of opponents being attacked", and "if three or more cards were
/// put into your graveyard from anywhere other than the battlefield this turn".
const SURVEILS: &[Scenario] = &[
    Scenario::new("Dimir Strandcatcher surveils 2 while two opponents are attacked")
        .seats(3)
        .battlefield(P0, &[STRANDCATCHER, BEARS, ELK])
        .library(P0, &[ISLAND, MOUNTAIN, names::SWAMP])
        .actions(&[
            ME.attacks_with(BEARS),
            at(ME, THEM),
            ME.attacks_with(ELK),
            at(ME, THIRD),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.picks_up_to(ISLAND),
            ME.picks_up_to(MOUNTAIN),
            ME.has_cards(Zone::Graveyard, 2),
        ]),
    // The spell itself and the two cards it milled.
    Scenario::new("Dimir Strandcatcher draws after three cards from the library and the stack")
        .interaction(&[MILL])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[STRANDCATCHER, ISLAND])
        .hand(P0, &[MILL])
        .library(P0, &[MOUNTAIN; 6])
        .actions(&[
            ME.casts(MILL),
            Resolve,
            ME.has_cards(Zone::Graveyard, 3),
            ME.has_cards(Zone::Hand, 1),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Dimir Strandcatcher counts no card put there from the battlefield")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[STRANDCATCHER, BEARS, ELK, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .library(P0, &[MOUNTAIN; 6])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BOLT),
            ME.targets(ELK),
            Resolve,
            ME.has_cards(Zone::Graveyard, 4),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    // CR 731.3: both cards of the merged permanent are put there from the battlefield, so only the
    // two spells count.
    Scenario::new("Dimir Strandcatcher counts no card of a merged permanent that died")
        .interaction(&[names::GEMRAZER, names::MURDER, BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(
            P0,
            &[
                STRANDCATCHER,
                BEARS,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[names::GEMRAZER, names::MURDER, BOLT])
        .library(P0, &[MOUNTAIN; 6])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::GEMRAZER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            ME.casts(names::MURDER),
            ME.targets(names::GEMRAZER),
            Resolve,
            ME.picks(BEARS),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.has_cards(Zone::Graveyard, 4),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
];

/// "Whenever you attack a player, target creature that's attacking that player gains first strike".
const FIRST_STRIKERS: &[Scenario] = &[
    Scenario::new("Ordruun Mentor offers only the creatures attacking the player attacked")
        .seats(3)
        .battlefield(P0, &[MENTOR, BEARS, ELK, GIANT])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.attacks_with(BEARS),
            at(ME, THEM),
            ME.attacks_with(ELK),
            at(ME, THEM),
            ME.attacks_with(GIANT),
            at(ME, THIRD),
            ME.done_attacking(),
            // The one about P1 is asked for a target among the two creatures that attack P1.
            ME.chooses(DecisionKind::TriggerOrder, MENTOR),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(BEARS),
            Resolve,
            Resolve,
        ]),
    Scenario::new("Ordruun Mentor does nothing for an attack on a planeswalker alone")
        .battlefield(P0, &[MENTOR, BEARS])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.attacks_with(BEARS),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.done_attacking(),
            stack(0),
        ]),
];

/// "If that player has another opponent who isn't being attacked, prevent all combat damage that
/// would be dealt to you this combat".
const SHIELDS: &[Scenario] = &[
    Scenario::new("Suppressor Skyguard's player takes no combat damage while another is spared")
        .seats(3)
        .battlefield(P0, &[BEARS])
        .permanents(P1, &[Permanent::new(SKYGUARD).tapped()])
        .actions(&[
            ME.attacks_with(BEARS),
            at(ME, THEM),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Suppressor Skyguard doesn't trigger while every opponent is attacked")
        .seats(3)
        .battlefield(P0, &[BEARS, ELK])
        .permanents(P1, &[Permanent::new(SKYGUARD).tapped()])
        .actions(&[
            ME.attacks_with(BEARS),
            at(ME, THEM),
            ME.attacks_with(ELK),
            at(ME, THIRD),
            stack(0),
        ]),
    // An attack on their planeswalker is no attack on the third player.
    Scenario::new("Suppressor Skyguard triggers while only another's planeswalker is attacked")
        .seats(3)
        .battlefield(P0, &[BEARS, ELK])
        .permanents(P1, &[Permanent::new(SKYGUARD).tapped()])
        .battlefield(P2, &[WALKER])
        .actions(&[
            ME.attacks_with(BEARS),
            at(ME, THEM),
            ME.attacks_with(ELK),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            stack(1),
            Resolve,
        ]),
    Scenario::new("Suppressor Skyguard doesn't trigger in a duel")
        .battlefield(P0, &[BEARS])
        .permanents(P1, &[Permanent::new(SKYGUARD).tapped()])
        .actions(&[ME.attacks_with(BEARS), stack(0)]),
];

/// "Whenever one or more creatures attack one of your opponents or a planeswalker they control,
/// those creatures gain menace until end of turn."
const MENACES: &[Scenario] = &[
    Scenario::new("Frontier Warmonger triggers once for an opponent and their planeswalker")
        .battlefield(P0, &[WARMONGER, BEARS, ELK])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.attacks_with(BEARS),
            AT_THE_DEFENDER,
            ME.attacks_with(ELK),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.done_attacking(),
            stack(1),
            Resolve,
        ]),
    Scenario::new("Frontier Warmonger gives menace to an attacker of a planeswalker")
        .battlefield(P0, &[WARMONGER, BEARS])
        .battlefield(P1, &[WALKER, ELK])
        .actions(&[
            ME.attacks_with(BEARS),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.done_attacking(),
            stack(1),
            Resolve,
            // One creature can't block it alone.
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has_loyalty(WALKER, 1),
        ]),
    // P1's creatures attack P2, another opponent of P0, and then P0.
    Scenario::new("Frontier Warmonger helps an opponent attack another, and not its own player")
        .seats(3)
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[WARMONGER])
        .battlefield(P1, &[BEARS, ELK])
        .actions(&[
            THEM.attacks_with(BEARS),
            at(THEM, THIRD),
            THEM.attacks_with(ELK),
            at(THEM, ME),
            stack(1),
            Resolve,
        ]),
];

/// "This creature can't attack a player it has already attacked this turn."
const REPEATS: &[Scenario] = &[
    Scenario::new("Port Razer attacks each opponent in a combat of its own")
        .seats(3)
        .battlefield(P0, &[RAZER])
        .actions(&[
            ME.attacks_with(RAZER),
            at(ME, THEM),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.tapped(RAZER, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // Only the third player is left to attack.
            ME.attacks_with(RAZER),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            THIRD.life(16),
            ME.tapped(RAZER, 0),
        ]),
    Scenario::new("Port Razer attacks the planeswalker of a player it attacked")
        .battlefield(P0, &[RAZER])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.attacks_with(RAZER),
            AT_THE_DEFENDER,
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RAZER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            THEM.controls(WALKER, 0),
        ]),
];

/// "+3/+3 for each opponent whose life total is less than half their starting life total".
const LOW_LIFE: &[Scenario] = &[
    Scenario::new("Anya gets nothing from an opponent at exactly half until they lose 3 life")
        .interaction(&[BOLT])
        .life(P1, 10)
        .battlefield(P0, &[ANYA, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.pt(ANYA, 4, 4),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(7),
            ME.pt(ANYA, 7, 7),
        ]),
    Scenario::new("Anya counts each of two opponents, and never her own player")
        .seats(3)
        .life(P0, 1)
        .life(P1, 9)
        .life(P2, 1)
        .battlefield(P0, &[ANYA])
        .actions(&[ME.pt(ANYA, 10, 10)]),
    Scenario::new("Anya has indestructible while an opponent is below half")
        .interaction(&[names::MURDER])
        .life(P1, 9)
        .battlefield(P0, &[ANYA, names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[names::MURDER])
        .actions(&[ME.casts(names::MURDER), Resolve, ME.controls(ANYA, 1)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WHITE, FOODS),
    (STRANDCATCHER, SURVEILS),
    (MENTOR, FIRST_STRIKERS),
    (SKYGUARD, SHIELDS),
    (WARMONGER, MENACES),
    (RAZER, REPEATS),
    (ANYA, LOW_LIFE),
];
