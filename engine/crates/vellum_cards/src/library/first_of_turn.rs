//! "If it's the first combat phase of the turn" and "if it's the first end step of the turn"
//! ([`vellum_card::Condition::FirstOfTurn`]) on abilities that add another, and a Vehicle "crewed
//! by" a creature this turn ([`vellum_card::Filter::CrewedByThisThisTurn`]). An extra turn after
//! a turn that another player controls ([`vellum_card::ControlSpan::NextTurnThenExtra`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

mod power_ups;

const GLOVE: &str = names::GENJI_GLOVE;
const BALTHIER: &str = names::BALTHIER_AND_FRAN;
const YSHTOLA: &str = names::YSHTOLA_RHUL;

/// A Vehicle with crew 1 and no other ability, 4/3, or 5/4 with Balthier and Fran.
const VEHICLE: &str = names::SLEEK_SCHOONER;
/// Draws a card as it enters.
const HARPER: &str = names::ROVING_HARPER;
const CREATURE: &str = props::VANILLA.card;

/// The creature attacks, deals its damage twice, untaps and attacks again in the additional
/// combat, where the ability doesn't trigger.
pub const ONE_MORE_COMBAT: &[Scenario] =
    &[
        Scenario::new("Genji Glove adds one combat and doesn't trigger in it")
            .battlefield(
                P0,
                &[
                    GLOVE,
                    CREATURE,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .actions(&[
                ME.activates(GLOVE, 2),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CREATURE),
                stack(1),
                Resolve,
                ME.tapped(CREATURE, 0),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(16),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CREATURE),
                stack(0),
                ME.tapped(CREATURE, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(12),
            ]),
    ];

/// The Vehicle that Balthier and Fran crewed attacks in both combats, and the ability triggers
/// in the first alone. A Vehicle crewed by another creature doesn't make it trigger.
pub const CREWED_BY: &[Scenario] = &[
    Scenario::new("Balthier and Fran crew a Vehicle and pay for one more combat")
        .interaction(&[VEHICLE])
        .battlefield(
            P0,
            &[
                BALTHIER,
                VEHICLE,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.activates(VEHICLE, 0),
            Resolve,
            ME.tapped(BALTHIER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VEHICLE),
            stack(1),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(15),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VEHICLE),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(10),
        ]),
    Scenario::new("a Vehicle crewed by another creature is not crewed by Balthier and Fran")
        .interaction(&[VEHICLE])
        .battlefield(
            P0,
            &[
                BALTHIER,
                VEHICLE,
                CREATURE,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.activates(VEHICLE, 0),
            ME.picks(CREATURE),
            // Balthier and Fran could be tapped too, though the crew cost needs no more power.
            ME.done_picking(),
            Resolve,
            ME.tapped(BALTHIER, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VEHICLE),
            ME.done_attacking(),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
];

/// The ability triggers in both end steps, and adds one only in the first.
pub const ONE_MORE_END_STEP: &[Scenario] =
    &[
        Scenario::new("Y'shtola Rhul returns a creature in two end steps and adds no third")
            .interaction(&[HARPER])
            .battlefield(P0, &[YSHTOLA, HARPER])
            .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.targets(HARPER),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.passes(),
                ME.targets(HARPER),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                advance_to(2, TurnStep::Upkeep),
                ME.has_cards(Zone::Hand, 2),
                ME.controls(HARPER, 1),
            ]),
    ];

/// The player who takes the extra cards of a combat is the one dealt the damage: Vaan's
/// controller exiles the top card of that player's library.
pub const DAMAGED_PLAYER: &[Scenario] = &[
    Scenario::new("two Rogues' damage exiles one card, which Vaan's controller casts")
        .interaction(&[names::EXILED_BOGGART, names::VENERABLE_MONK])
        .battlefield(
            P0,
            &[
                VAAN,
                names::EXILED_BOGGART,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .library(P1, &[names::VENERABLE_MONK, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VAAN),
            ME.attacks_with(names::EXILED_BOGGART),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, names::VENERABLE_MONK),
            // The Monk, and the ability of casting a spell its caster doesn't own above it.
            stack(2),
            Resolve,
            ME.pt(VAAN, 3, 3),
            ME.pt(names::EXILED_BOGGART, 3, 3),
            Resolve,
            ME.controls(names::VENERABLE_MONK, 1),
            ME.controls(TREASURE, 0),
            THEM.life(16),
        ]),
    Scenario::new("a land can't be cast, so Vaan makes a Treasure")
        .battlefield(P0, &[VAAN])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VAAN),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.has(Zone::Exile, names::ISLAND, 1),
            ME.controls(TREASURE, 1),
        ]),
];

const EMRAKUL: &str = names::EMRAKUL_THE_PROMISED_END;
const WARP: &str = names::TIME_WARP;
const VAULT: &str = names::TIME_VAULT;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;

/// P0 casts Emrakul for its full cost. Each player draws only their own kind of land, and P1
/// also holds Forests: who plays P1's Forest in a turn is who decides for P1 in it.
const fn promised(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[ISLAND; 13])
        .hand(P0, &[EMRAKUL])
        .hand(P1, &[FOREST; 3])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[names::PLAINS; 5])
}

/// [`promised`] among three players.
const fn promised_pod(name: &'static str) -> Scenario {
    POD.titled(name)
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[ISLAND; 13])
        .hand(P0, &[EMRAKUL])
        .hand(P1, &[FOREST; 3])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[names::PLAINS; 5])
        .library(P2, &[names::SWAMP; 4])
}

/// The extra turn follows the turn that is controlled, whichever turn that turns out to be, and
/// its player decides for themself in it ([CR 500.7], [CR 724.1b]).
///
/// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
/// [CR 724.1b]: https://yawgatog.com/resources/magic-rules/#R7241b
pub const EXTRA_AFTER_CONTROLLED: &[Scenario] = &[
    promised("the extra turn after the controlled turn is the opponent's own").actions(&[
        ME.casts(EMRAKUL),
        Resolve,
        Resolve,
        ME.controls(EMRAKUL, 1),
        advance_to(2, TurnStep::PrecombatMain),
        ME.plays(FOREST),
        THEM.controls(FOREST, 1),
        advance_to(3, TurnStep::PrecombatMain),
        THEM.plays(FOREST),
        THEM.controls(FOREST, 2),
        advance_to(4, TurnStep::PrecombatMain),
        ME.plays(ISLAND),
    ]),
    // "It resolves even if that spell is countered."
    promised("countering the spell stops neither the control nor the extra turn")
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[FOREST, FOREST, props::INSTANT.card])
        .actions(&[
            ME.casts(EMRAKUL),
            Resolve,
            ME.passes(),
            // Nobody can respond, so it resolves at once.
            THEM.casts(props::INSTANT.card),
            ME.has(Zone::Graveyard, EMRAKUL, 1),
            advance_to(2, TurnStep::PrecombatMain),
            ME.plays(FOREST),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.plays(FOREST),
            THEM.controls(FOREST, 2),
            advance_to(4, TurnStep::PrecombatMain),
            ME.plays(ISLAND),
        ]),
    // P1 skips their turn to untap Time Vault, so P0's turn 2 is next. The control and the extra
    // turn both wait for turn 3, the next one that P1 takes.
    promised("a skipped turn delays the controlled turn and the extra turn")
        .interaction(&[VAULT])
        .permanents(P1, &[Permanent::new(VAULT).tapped()])
        .actions(&[
            ME.casts(EMRAKUL),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::End),
            ME.passes(),
            THEM.picks_up_to(VAULT),
            advance_to(2, TurnStep::PrecombatMain),
            ME.plays(ISLAND),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.passes(),
            // P1 could activate the untapped Time Vault.
            THEM.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(FOREST),
            THEM.controls(FOREST, 1),
            advance_to(4, TurnStep::PrecombatMain),
            THEM.plays(FOREST),
            THEM.controls(FOREST, 2),
        ]),
    // The turn that Time Warp adds is the next one that P1 takes. The turn after it is the one
    // that Emrakul adds, and P1's turn in the turn order comes third.
    promised("an extra turn that comes first is the controlled one")
        .interaction(&[WARP])
        .battlefield(P0, &[ISLAND; 18])
        .hand(P0, &[EMRAKUL, WARP])
        .actions(&[
            ME.casts(EMRAKUL),
            Resolve,
            Resolve,
            ME.casts(WARP),
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.plays(FOREST),
            THEM.controls(FOREST, 1),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.plays(FOREST),
            advance_to(4, TurnStep::PrecombatMain),
            THEM.plays(FOREST),
            THEM.controls(FOREST, 3),
            advance_to(5, TurnStep::PrecombatMain),
            ME.plays(ISLAND),
        ]),
    promised("the caster's own extra turn comes before the controlled turn")
        .interaction(&[WARP])
        .battlefield(P0, &[ISLAND; 18])
        .hand(P0, &[EMRAKUL, WARP])
        .actions(&[
            ME.casts(EMRAKUL),
            Resolve,
            Resolve,
            ME.casts(WARP),
            ME.targets_player(ME),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.plays(ISLAND),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(FOREST),
            THEM.controls(FOREST, 1),
            advance_to(4, TurnStep::PrecombatMain),
            THEM.plays(FOREST),
            THEM.controls(FOREST, 2),
            advance_to(5, TurnStep::PrecombatMain),
            ME.plays(ISLAND),
        ]),
    // Four card types in the graveyard take {4} off each Emrakul's cost, and each one's ability
    // adds a turn, though only one of them controls P1.
    promised("each of two Emrakuls adds its own extra turn")
        .battlefield(P0, &[ISLAND; 18])
        .hand(P0, &[EMRAKUL, EMRAKUL])
        .graveyard(
            P0,
            &[
                CREATURE,
                props::INSTANT.card,
                props::SORCERY.card,
                ISLAND,
                ISLAND,
            ],
        )
        .actions(&[
            ME.casts(EMRAKUL),
            ME.tapped(ISLAND, 9),
            Resolve,
            Resolve,
            ME.casts(EMRAKUL),
            ME.tapped(ISLAND, 18),
            Resolve,
            Resolve,
            // The legend rule keeps one of the two, which are alike, without asking.
            ME.controls(EMRAKUL, 1),
            advance_to(2, TurnStep::PrecombatMain),
            ME.plays(FOREST),
            THEM.controls(FOREST, 1),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.plays(FOREST),
            advance_to(4, TurnStep::PrecombatMain),
            THEM.plays(FOREST),
            THEM.controls(FOREST, 3),
            advance_to(5, TurnStep::PrecombatMain),
            ME.plays(ISLAND),
        ]),
];

/// Among three players: "The last one to be created is the one that works" ([CR 724.1a]), but the
/// other control's extra turn stays. So does the extra turn of a caster who has left, and a
/// departed player takes none ([CR 800.4a], [CR 800.4k]).
///
/// [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
/// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
/// [CR 800.4k]: https://yawgatog.com/resources/magic-rules/#R8004k
pub const EXTRA_AMONG_THREE: &[Scenario] = &[
    promised_pod("a later Mindslaver controls the turn and Emrakul still adds one")
        .interaction(&[ADELINE, URZA, REKI, names::MINDSLAVER])
        .battlefield(
            P2,
            &[
                names::MINDSLAVER,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .actions(&[
            Player(P0).casts(EMRAKUL),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            Resolve,
            Player(P0).passes(),
            Player(P2).activates(names::MINDSLAVER, 0),
            Player(P2).targets_player(Player(P1)),
            advance_to(2, TurnStep::PrecombatMain),
            Player(P2).plays(FOREST),
            Player(P1).controls(FOREST, 1),
            advance_to(3, TurnStep::PrecombatMain),
            Player(P1).plays(FOREST),
            Player(P1).controls(FOREST, 2),
            advance_to(4, TurnStep::PrecombatMain),
            Player(P2).plays(names::SWAMP),
        ]),
    promised_pod("the extra turn stays after the caster leaves the game").actions(&[
        Player(P0).casts(EMRAKUL),
        Player(P0).targets_player(Player(P1)),
        Resolve,
        Resolve,
        Action::Concede { player: P0 },
        advance_to(2, TurnStep::PrecombatMain),
        Player(P1).plays(FOREST),
        advance_to(3, TurnStep::PrecombatMain),
        Player(P1).plays(FOREST),
        Player(P1).controls(FOREST, 2),
        advance_to(4, TurnStep::PrecombatMain),
        Player(P2).plays(names::SWAMP),
    ]),
    promised_pod("a target who leaves first takes neither turn").actions(&[
        Player(P0).casts(EMRAKUL),
        Player(P0).targets_player(Player(P1)),
        Resolve,
        Resolve,
        Action::Concede { player: P1 },
        advance_to(2, TurnStep::PrecombatMain),
        Player(P2).plays(names::SWAMP),
        advance_to(3, TurnStep::PrecombatMain),
        Player(P0).plays(ISLAND),
    ]),
    // "If the targeted player loses the game while you control their turn during a multiplayer
    // game, the extra turn never begins."
    promised_pod("a target who leaves during the controlled turn takes no extra turn").actions(&[
        Player(P0).casts(EMRAKUL),
        Player(P0).targets_player(Player(P1)),
        Resolve,
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        Player(P0).plays(FOREST),
        Action::Concede { player: P1 },
        advance_to(3, TurnStep::PrecombatMain),
        Player(P2).plays(names::SWAMP),
        advance_to(4, TurnStep::PrecombatMain),
        Player(P0).plays(ISLAND),
    ]),
];

const VAAN: &str = names::VAAN_STREET_THIEF;
const TREASURE: &str = "Treasure Token";

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GLOVE, ONE_MORE_COMBAT),
    (BALTHIER, CREWED_BY),
    (YSHTOLA, ONE_MORE_END_STEP),
    (VAAN, DAMAGED_PLAYER),
    (EMRAKUL, EXTRA_AFTER_CONTROLLED),
    (EMRAKUL, EXTRA_AMONG_THREE),
    (power_ups::SPIRIT, power_ups::FREE),
    (power_ups::BOY, power_ups::WATCHED),
];
