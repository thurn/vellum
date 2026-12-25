//! What a turn remembers about damage, attacks, graveyards and sacrifices ([CR 608.2i]): "Some
//! effects look back in time and require information about previous game states and actions rather
//! than considering the current game state." How many sources a player controlled dealt damage,
//! how many creatures attacked, how many cards or permanents were put into graveyards, and whether
//! a creature dealt damage, asked by a condition, an amount, a spell's own cost and a cost paid
//! with a creature.
//!
//! [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i

use vellum_card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props, tokens};

const MASKS: &str = names::CASE_OF_THE_BURNING_MASKS;
const EXPRESS: &str = names::CASE_OF_THE_GATEWAY_EXPRESS;
const KISS: &str = names::CASE_OF_THE_GORGONS_KISS;
const MACABRE: &str = names::MACABRE_RECONSTRUCTION;
const RAMPAGE: &str = names::ANZRAGS_RAMPAGE;
const DETONATION: &str = names::SUSPICIOUS_DETONATION;
const GREED: &str = names::TREACHEROUS_GREED;
const RESEARCH: &str = names::ROWDY_RESEARCH;
const FRENZY: &str = names::WITCHSTALKER_FRENZY;

const BOLT: &str = names::LIGHTNING_BOLT;
/// "{T}: This creature deals 1 damage to any target."
const PINGER: &str = names::PRODIGAL_PYROMANCER;
/// "When this creature enters, it deals 4 damage to target creature."
const KAVU: &str = names::FLAMETONGUE_KAVU;
/// "Exile target creature you control, then return it to the battlefield under its owner's
/// control."
const BLINK: &str = names::EPHEMERATE;
/// "{1}, Sacrifice this creature: It deals 2 damage to any target."
const HAULER: &str = names::EMBER_HAULER;
/// A 4/4 creature card with a mutate cost of {1}{G}{G}.
const MUTANT: &str = names::GEMRAZER;
/// "You may have this creature enter as a copy of any nonland permanent on the battlefield."
const COPY: &str = names::CLEVER_IMPERSONATOR;
/// A 1/1 with double strike.
const DOUBLE_STRIKER: &str = names::VIASHINO_SLAUGHTERMASTER;
/// "Untap all creatures that attacked this turn. After this main phase, there is an additional
/// combat phase followed by an additional main phase."
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
/// "Whenever this creature attacks, create two 1/1 white Cat creature tokens with lifelink that are
/// tapped and attacking."
const WARLEADER: &str = names::LEONIN_WARLEADER;
/// "Mill two cards, then draw a card."
const MILL: &str = names::MENTAL_NOTE;
/// "Create a Treasure token."
const TREASURE_MAKER: &str = names::STRIKE_IT_RICH;
/// "{T}, Sacrifice this artifact: Exile target player's graveyard."
const CRYPT: &str = names::TORMODS_CRYPT;
const COUNTER: &str = props::INSTANT.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;

/// Whether player 0 can cast `card` from their hand.
const fn can_cast(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card,
        available,
    })
}

/// Player 0 goes to combat, where the attackers are declared next.
const TO_COMBAT: [Action; 2] = [advance_to(1, TurnStep::BeginningOfCombat), ME.passes()];

/// "Three or more sources you controlled dealt damage this turn" ([CR 120.1]): "An object that
/// deals damage is the source of that damage." A spell is one, a permanent that dealt damage twice
/// is one and no more, and a permanent that left and returned is another ([CR 400.7]).
///
/// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
const DAMAGE_SOURCES: &[Scenario] = &[
    Scenario::new("A creature and two spells are three sources that solve Burning Masks")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[BOLT, PINGER])
        .battlefield(
            P0,
            &[
                MASKS,
                PINGER,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, BOLT])
        .library(P0, &[names::FOREST, BOLT, names::SWAMP, names::ISLAND])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(13),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.activates(MASKS, 2),
            Resolve,
            ME.picks(BOLT),
            ME.has(Zone::Exile, names::FOREST, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(10),
        ]),
    Scenario::new("A creature that deals damage twice is one source")
        .interaction(&[BOLT, DOUBLE_STRIKER])
        .battlefield(P0, &[MASKS, DOUBLE_STRIKER, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            TO_COMBAT[0],
            TO_COMBAT[1],
            ME.attacks_with(DOUBLE_STRIKER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    Scenario::new("A creature that left and returned is another source")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[BOLT, KAVU, BLINK])
        .battlefield(
            P0,
            &[
                MASKS,
                names::PLAINS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[KAVU, BLINK, BOLT])
        .battlefield(P1, &[BEARS, WOLF])
        .actions(&[
            ME.casts(KAVU),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            ME.casts(BLINK),
            Resolve,
            ME.targets(WOLF),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.controls(WOLF, 0),
            advance_to(1, TurnStep::End),
            stack(1),
        ]),
    Scenario::new("The sources an opponent controlled don't count for you")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[BOLT])
        .battlefield(P0, &[MASKS, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.life(14),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    // It has left the battlefield before its ability deals the damage.
    Scenario::new("A creature sacrificed for its own ability is a source its controller had")
        .at(2, P1, TurnStep::PostcombatMain)
        .interaction(&[BOLT, HAULER])
        .battlefield(P0, &[HAULER, names::MOUNTAIN])
        .battlefield(P1, &[MASKS, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.activates(HAULER, 0),
            ME.targets_player(THEM),
            THEM.life(18),
            ME.life(14),
            advance_to(2, TurnStep::End),
            stack(0),
        ]),
];

/// "Three or more creatures attacked this turn" ([CR 508.3a]): "triggers if that creature is
/// declared as an attacker". One that has died since still counts, one that attacks in two combats
/// counts once, and one put onto the battlefield attacking doesn't count.
///
/// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
const CREATURES_ATTACKED: &[Scenario] = &[
    Scenario::new("An attacker that died counts for Gateway Express")
        .interaction(&[BOLT])
        .battlefield(P0, &[EXPRESS, BEARS, WOLF, SAMBAR])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            TO_COMBAT[0],
            TO_COMBAT[1],
            THEM.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(WOLF),
            ME.attacks_with(SAMBAR),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            ME.controls(BEARS, 0),
            advance_to(1, TurnStep::End),
            ME.pt(WOLF, 3, 3),
            stack(1),
            Resolve,
            ME.pt(WOLF, 4, 3),
        ]),
    Scenario::new("Two creatures that attack in two combats are two creatures")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[
                EXPRESS,
                BEARS,
                WOLF,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[ASSAULT])
        .actions(&[
            TO_COMBAT[0],
            TO_COMBAT[1],
            ME.attacks_with(BEARS),
            ME.attacks_with(WOLF),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(WOLF),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(10),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    Scenario::new("Tokens that entered attacking didn't attack")
        .interaction(&[WARLEADER])
        .battlefield(P0, &[EXPRESS, WARLEADER])
        .actions(&[
            TO_COMBAT[0],
            TO_COMBAT[1],
            ME.attacks_with(WARLEADER),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls("Cat Token", 2),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
];

/// "Three or more creature cards were put into graveyards from anywhere this turn": into any
/// player's, from the library, the stack and the battlefield alike. A card is judged as the card
/// it is in the graveyard, so a land that was a creature doesn't count, and "A token isn't a card"
/// ([CR 111.6]).
///
/// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
const CREATURE_CARDS_BURIED: &[Scenario] = &[
    Scenario::new("Creature cards milled, countered and killed solve Gorgon's Kiss")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[BOLT, MILL])
        .battlefield(
            P0,
            &[
                KISS,
                names::ISLAND,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[MILL, BEARS, BOLT])
        .library(P0, &[SAMBAR, names::SWAMP, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[names::ISLAND, names::ISLAND, WOLF])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(MILL),
            Resolve,
            ME.casts(BEARS),
            ME.passes(),
            THEM.casts(COUNTER),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.casts(BOLT),
            ME.targets(WOLF),
            Resolve,
            THEM.has(Zone::Graveyard, WOLF, 1),
            advance_to(1, TurnStep::End),
            ME.creature(KISS, false),
            stack(1),
            Resolve,
            ME.creature(KISS, true),
            ME.pt(KISS, 4, 4),
        ]),
    Scenario::new("A token and an animated land are no creature cards")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[BOLT, MILL, names::MUTAVAULT, names::RAISE_THE_ALARM])
        .battlefield(
            P0,
            &[
                KISS,
                names::MUTAVAULT,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[MILL, names::RAISE_THE_ALARM, BOLT, BOLT])
        .library(P0, &[SAMBAR, BEARS, names::SWAMP, names::SWAMP])
        .actions(&[
            ME.casts(MILL),
            Resolve,
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.casts(BOLT),
            ME.targets("Soldier Token"),
            Resolve,
            ME.controls("Soldier Token", 1),
            ME.activates(names::MUTAVAULT, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets(names::MUTAVAULT),
            Resolve,
            ME.has(Zone::Graveyard, names::MUTAVAULT, 1),
            ME.has(Zone::Graveyard, SAMBAR, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    // CR 731.3: "each of the individual components are put into the appropriate zone."
    Scenario::new("The cards of a merged creature are two creature cards")
        .interaction(&[MUTANT, names::TERMINATE, BOLT])
        .battlefield(
            P0,
            &[
                KISS,
                BEARS,
                SAMBAR,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::SWAMP,
            ],
        )
        .hand(P0, &[MUTANT, names::TERMINATE, BOLT])
        .actions(&[
            Action::Cast {
                player: P0,
                card: MUTANT,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            ME.casts(names::TERMINATE),
            ME.targets(MUTANT),
            Resolve,
            ME.picks(BEARS),
            ME.casts(BOLT),
            ME.targets(SAMBAR),
            Resolve,
            ME.has_cards(Zone::Graveyard, 5),
            advance_to(1, TurnStep::End),
            stack(1),
        ]),
    Scenario::new("A creature card that was a copy of an artifact is a creature card")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[COPY, MILL, CRYPT])
        .battlefield(
            P0,
            &[
                KISS,
                CRYPT,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[COPY, MILL])
        .library(P0, &[SAMBAR, BEARS, names::SWAMP, names::SWAMP])
        .actions(&[
            ME.casts(COPY),
            Resolve,
            ME.picks_up_to(CRYPT),
            ME.controls(CRYPT, 2),
            ME.casts(MILL),
            Resolve,
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Graveyard, COPY, 1),
            advance_to(1, TurnStep::End),
            stack(1),
        ]),
];

/// "This spell costs {2} less to cast if a creature card was put into your graveyard from anywhere
/// this turn."
const BURIED_FOR_A_COST: &[Scenario] = &[
    Scenario::new("Macabre Reconstruction costs {2} less after your creature died")
        .interaction(&[BOLT])
        .battlefield(P0, &[BEARS, names::MOUNTAIN, names::SWAMP, names::SWAMP])
        .hand(P0, &[MACABRE, BOLT])
        .actions(&[
            can_cast(MACABRE, false),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(MACABRE),
            ME.target_count(1),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("A creature card in an opponent's graveyard makes it no cheaper")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::MOUNTAIN, names::SWAMP, names::SWAMP])
        .hand(P0, &[MACABRE, BOLT])
        .graveyard(P0, &[SAMBAR])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            can_cast(MACABRE, false),
        ]),
];

/// "Where X is the number of artifacts that were put into graveyards from the battlefield this
/// turn": tokens included, for whatever reason, and read after the spell destroyed some.
const ARTIFACTS_BURIED: &[Scenario] = &[
    Scenario::new("Anzrag's Rampage counts a Treasure and what it destroyed")
        .interaction(&[TREASURE_MAKER, CRYPT])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[TREASURE_MAKER, RAMPAGE])
        .library(
            P0,
            &[
                names::FOREST,
                BEARS,
                names::FOREST,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .battlefield(P1, &[THOPTER, CRYPT])
        .actions(&[
            ME.casts(TREASURE_MAKER),
            Resolve,
            ME.controls(tokens::TREASURE_TOKEN, 1),
            // Four Mountains and the Treasure pay for it.
            ME.casts(RAMPAGE),
            Resolve,
            ME.yes(),
            THEM.controls(THOPTER, 0),
            THEM.controls(CRYPT, 0),
            ME.has(Zone::Exile, names::FOREST, 2),
            ME.controls(BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::End),
            THEM.life(18),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("An artifact card countered on the stack was not on the battlefield")
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[THOPTER, RAMPAGE])
        .library(P0, &[BEARS, names::SWAMP])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(THOPTER),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, THOPTER, 1),
            ME.casts(RAMPAGE),
            Resolve,
            ME.has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Library, 2),
        ]),
];

/// "This spell costs {3} less to cast if you've sacrificed an artifact this turn." The condition is
/// read as the cost is determined ([CR 601.2f]).
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
const SACRIFICED_FOR_A_COST: &[Scenario] = &[
    Scenario::new("Suspicious Detonation costs {3} less after you sacrificed an artifact")
        .interaction(&[CRYPT])
        .battlefield(P0, &[CRYPT, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[DETONATION])
        .battlefield(P1, &[WOLF])
        .actions(&[
            can_cast(DETONATION, false),
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(DETONATION),
            Resolve,
            THEM.has(Zone::Graveyard, WOLF, 1),
        ]),
    Scenario::new("An artifact an opponent sacrificed makes it no cheaper")
        .interaction(&[CRYPT, BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 6])
        .hand(P0, &[DETONATION, BOLT])
        .battlefield(P1, &[WOLF, CRYPT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.activates(CRYPT, 0),
            THEM.targets_player(ME),
            THEM.controls(CRYPT, 0),
            ME.casts(DETONATION),
            ME.tapped(names::MOUNTAIN, 6),
            Resolve,
            THEM.has(Zone::Graveyard, WOLF, 1),
        ]),
];

/// "Sacrifice a creature that dealt damage this turn": noncombat damage counts, and a creature
/// that left and returned is a new object that has dealt none ([CR 400.7]). With no such creature
/// the spell can't be cast ([CR 118.3]): "A player can't pay a cost without having the necessary
/// resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
const DEALT_DAMAGE: &[Scenario] = &[
    Scenario::new("Treacherous Greed takes the creature that dealt damage")
        .interaction(&[PINGER])
        .battlefield(
            P0,
            &[PINGER, BEARS, names::PLAINS, names::SWAMP, names::SWAMP],
        )
        .hand(P0, &[GREED])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            can_cast(GREED, false),
            ME.activates(PINGER, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(GREED),
            ME.has(Zone::Graveyard, PINGER, 1),
            ME.controls(BEARS, 1),
            Resolve,
            THEM.life(16),
            ME.life(23),
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("A creature that left and returned has dealt no damage")
        .interaction(&[PINGER, BLINK])
        .battlefield(
            P0,
            &[
                PINGER,
                names::PLAINS,
                names::PLAINS,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[GREED, BLINK])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets_player(THEM),
            Resolve,
            can_cast(GREED, true),
            ME.casts(BLINK),
            Resolve,
            ME.controls(PINGER, 1),
            can_cast(GREED, false),
        ]),
];

/// "This spell costs {1} less to cast for each creature that attacked this turn": every player's
/// attackers, each creature once ([CR 508.3a]): "triggers if that creature is declared as an
/// attacker". One that has died since still counts.
///
/// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
const ATTACKED_FOR_EACH: &[Scenario] =
    &[
        Scenario::new("An opponent's attackers make Witchstalker Frenzy cheaper, a dead one too")
            .interaction(&[BOLT])
            .battlefield(P0, &[BEARS, WOLF])
            .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
            .hand(P1, &[BOLT, FRENZY])
            .actions(&[
                TO_COMBAT[0],
                TO_COMBAT[1],
                THEM.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(WOLF),
                THEM.casts(BOLT),
                THEM.targets(BEARS),
                Resolve,
                ME.controls(BEARS, 0),
                ME.passes(),
                THEM.casts(FRENZY),
                ME.controls(WOLF, 0),
            ]),
    ];

/// The same clause on [`RESEARCH`], cast by the attacking player after combat.
const ATTACKED_THEN_DIED: &[Scenario] =
    &[
        Scenario::new("Rowdy Research costs {2} less after two attackers, though one died")
            .interaction(&[BOLT])
            .battlefield(
                P0,
                &[
                    BEARS,
                    WOLF,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::ISLAND,
                ],
            )
            .hand(P0, &[RESEARCH])
            .library(P0, &[names::FOREST, names::SWAMP, SAMBAR])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[BOLT])
            .actions(&[
                TO_COMBAT[0],
                TO_COMBAT[1],
                THEM.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(WOLF),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(RESEARCH),
                Resolve,
                ME.has(Zone::Hand, SAMBAR, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MASKS, DAMAGE_SOURCES),
    (EXPRESS, CREATURES_ATTACKED),
    (KISS, CREATURE_CARDS_BURIED),
    (MACABRE, BURIED_FOR_A_COST),
    (RAMPAGE, ARTIFACTS_BURIED),
    (DETONATION, SACRIFICED_FOR_A_COST),
    (GREED, DEALT_DAMAGE),
    (FRENZY, ATTACKED_FOR_EACH),
    (RESEARCH, ATTACKED_THEN_DIED),
];
