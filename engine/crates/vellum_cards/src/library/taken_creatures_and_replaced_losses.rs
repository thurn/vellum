//! Creatures that enter under another player's control ([`vellum_card::Rewrite::EntersUnder`]), the
//! loss of the game replaced by instructions ([`vellum_card::Replacement::IF_YOU_WOULD_LOSE`]),
//! damage prevented with cards exiled from a graveyard for it
//! ([`vellum_card::Rewrite::PreventAndExileFromGraveyard`]), and a limit on nonartifact spells.

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, Counters, GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack, wins};

use crate::names;

const SPECIMENS: &str = names::GATHER_SPECIMENS;
const MIRROR: &str = names::LICHS_MIRROR;
const COIL: &str = names::IMMORTAL_COIL;
const CANONIST: &str = names::ETHERSWORN_CANONIST;

const ALARM: &str = names::RAISE_THE_ALARM;
const ANGEL: &str = names::PLATINUM_ANGEL;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const CLONE: &str = names::CLONE;
const GIANT: &str = names::HILL_GIANT;
const HERO: &str = names::HERO_OF_BLADEHOLD;
const LEYLINE: &str = names::LEYLINE_OF_PUNISHMENT;
const OFFERING: &str = names::HARMLESS_OFFERING;
const PROLOGUE: &str = names::PROLOGUE_TO_PHYRESIS;
const RING: &str = names::SOL_RING;
const SOLDIER: &str = "Soldier Token";
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// You have Gather Specimens and its mana in the opponent's main phase.
const fn specimens(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[ISLAND; 6])
        .hand(P0, &[SPECIMENS])
        .at(2, P1, TurnStep::PrecombatMain)
}

/// "If a creature would enter the battlefield under an opponent's control this turn, it enters under
/// your control instead." ([CR 614.1a]): "Effects that use the word “instead” are replacement
/// effects."
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
const TAKEN: &[Scenario] = &[
    specimens("Gather Specimens takes the creature of a spell on the stack")
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(SPECIMENS),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 0),
        ]),
    specimens("Gather Specimens takes creature tokens and leaves other permanents")
        .interaction(&[ALARM, RING])
        .battlefield(P1, &[PLAINS, PLAINS, PLAINS])
        .hand(P1, &[ALARM, RING])
        .actions(&[
            THEM.passes(),
            ME.casts(SPECIMENS),
            Resolve,
            THEM.casts(ALARM),
            Resolve,
            ME.controls(SOLDIER, 2),
            THEM.controls(SOLDIER, 0),
            THEM.casts(RING),
            Resolve,
            THEM.controls(RING, 1),
        ]),
    specimens("Gather Specimens takes a creature that an effect puts onto the battlefield")
        .interaction(&[names::ZOMBIFY])
        .battlefield(P1, &[SWAMP; 4])
        .hand(P1, &[names::ZOMBIFY])
        .graveyard(P1, &[GIANT])
        .actions(&[
            THEM.casts(names::ZOMBIFY),
            ME.casts(SPECIMENS),
            Resolve,
            ME.controls(GIANT, 1),
        ]),
    // "If Clone would enter under an opponent's control, you choose which creature it copies as it
    // enters under your control": the player it enters under is settled first (see CR 616.1b).
    specimens("the player who takes a Clone chooses what it copies")
        .interaction(&[CLONE])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, BEARS, GIANT])
        .hand(P1, &[CLONE])
        .actions(&[
            THEM.casts(CLONE),
            ME.casts(SPECIMENS),
            Resolve,
            Resolve,
            ME.picks_up_to(GIANT),
            ME.controls(GIANT, 1),
            THEM.controls(GIANT, 1),
        ]),
    // "The Wizard will not enter with a +1/+1 counter on it": its new controller's effects apply.
    specimens("a creature taken gets no counter from an effect of the player it was taken from")
        .interaction(&[names::MASTER_BIOMANCER])
        .battlefield(P1, &[names::MASTER_BIOMANCER, FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(SPECIMENS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 0),
        ]),
    // Each effect applies once: the creature goes to the other player and back.
    specimens("two opposing Gather Specimens leave a creature with who would control it")
        .battlefield(
            P1,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST,
            ],
        )
        .hand(P1, &[SPECIMENS, BEARS])
        .actions(&[
            THEM.casts(SPECIMENS),
            Resolve,
            THEM.casts(BEARS),
            ME.casts(SPECIMENS),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.controls(BEARS, 0),
        ]),
    // "If an effect would put a creature onto the battlefield attacking under the control of any
    // player except an attacking player, that creature does enter the battlefield, but it's never
    // considered to be an attacking creature" (see CR 506.3b).
    specimens("attacking creature tokens that are taken do not attack")
        .interaction(&[HERO, BOLT])
        // Something to cast, so the game stops during combat.
        .battlefield(P1, &[HERO, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.passes(),
            ME.casts(SPECIMENS),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(HERO),
            Action::order_trigger(P1, HERO, 0),
            advance_to(2, TurnStep::DeclareAttackers),
            Resolve,
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.tapped(SOLDIER, 2),
            ME.attacking(SOLDIER, 0),
        ]),
    Scenario::new("Gather Specimens leaves you your own creatures and ends with the turn")
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST,
            ],
        )
        .hand(P0, &[SPECIMENS, BEARS])
        .library(P0, &[ISLAND; 3])
        .battlefield(P1, &[FOREST, FOREST])
        .library(P1, &[FOREST; 3])
        .hand(P1, &[BEARS])
        .actions(&[
            ME.casts(SPECIMENS),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    // The would-be controller chooses, and then the new one among the rest.
    Scenario::new(
        "a player with two opposing Gather Specimens chooses who takes the creature first",
    )
    .interaction(&[
        names::ADELINE_RESPLENDENT_CATHAR,
        names::URZA_LORD_HIGH_ARTIFICER,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
    ])
    .seats(3)
    .format(GameFormat::Commander)
    .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
    .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
    .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
    .battlefield(P0, &[FOREST, FOREST])
    .hand(P0, &[BEARS])
    .battlefield(P1, &[ISLAND; 6])
    .hand(P1, &[SPECIMENS])
    .battlefield(P2, &[ISLAND; 6])
    .hand(P2, &[SPECIMENS])
    .actions(&[
        Player(P0).passes(),
        Player(P1).casts(SPECIMENS),
        Resolve,
        Player(P0).passes(),
        Player(P2).casts(SPECIMENS),
        Player(P0).casts(BEARS),
        Resolve,
        Player(P0).picks(SPECIMENS),
        // The first player's creature is an opponent's for the second.
        Player(P2).controls(BEARS, 1),
        Player(P1).controls(BEARS, 0),
        Player(P0).controls(BEARS, 0),
    ]),
];

/// You control Lich's Mirror at 3 life, with cards to draw, and the opponent has Lightning Bolt.
const fn mirror(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[BOLT])
        .life(P0, 3)
        .library(P0, &[ISLAND; 10])
        .hand(P1, &[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
}

/// Poison counters one short of a loss.
const NINE_POISON: &[Counters] = &[Counters {
    kind: CounterKind::Poison,
    count: 9,
}];

/// "If you would lose the game, instead shuffle your hand, your graveyard, and all permanents you
/// own into your library, then draw seven cards and your life total becomes 20."
const REFLECTED: &[Scenario] = &[
    mirror("Lich's Mirror shuffles everything you own, itself too, and draws seven")
        .battlefield(P0, &[MIRROR, ISLAND, BEARS])
        .hand(P0, &[GIANT])
        .graveyard(P0, &[GIANT])
        .battlefield(P1, &[MOUNTAIN, BEARS])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.has_cards(Zone::Hand, 7),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Battlefield, 0),
            ME.has_cards(Zone::Library, 8),
            THEM.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    mirror("Lich's Mirror takes back what an opponent controls of yours")
        .interaction(&[BOLT, names::ACT_OF_TREASON])
        .battlefield(P0, &[MIRROR, BEARS])
        .battlefield(P1, &[MOUNTAIN; 4])
        .hand(P1, &[BOLT, names::ACT_OF_TREASON])
        .actions(&[
            THEM.casts(names::ACT_OF_TREASON),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(20),
            THEM.controls(BEARS, 0),
        ]),
    mirror("Lich's Mirror leaves you what an opponent owns")
        .interaction(&[BOLT, OFFERING])
        .battlefield(P0, &[MIRROR])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, GIANT])
        .hand(P1, &[BOLT, OFFERING])
        .actions(&[
            THEM.casts(OFFERING),
            THEM.targets(GIANT),
            Resolve,
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.controls(MIRROR, 0),
            ME.controls(GIANT, 1),
        ]),
    // "Lich's Mirror doesn't remove poison counters", and by then it is in the library.
    Scenario::new("your own Lich's Mirror saves you from ten poison counters once")
        .interaction(&[PROLOGUE])
        .player_counters(P0, NINE_POISON)
        .battlefield(P0, &[MIRROR])
        .library(P0, &[ISLAND; 12])
        .battlefield(P1, &[ISLAND; 3])
        .hand(P1, &[PROLOGUE])
        .library(P1, &[ISLAND; 3])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[THEM.casts(PROLOGUE), Resolve, wins(THEM)]),
    // "You'll be unable to complete at least one of those draws and you'll lose the game."
    mirror("Lich's Mirror does not save you with fewer than seven cards")
        .battlefield(P0, &[MIRROR])
        .library(P0, &[ISLAND; 5])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            wins(THEM),
        ]),
    // "You can't draw them as part of Lich's Mirror's effect": six cards and a token are too few.
    mirror("tokens that Lich's Mirror shuffles away are never drawn")
        .interaction(&[BOLT, ALARM])
        .battlefield(P0, &[MIRROR])
        .permanents(P0, &[Permanent::token(SOLDIER)])
        .graveyard(P0, &[ALARM])
        .library(P0, &[ISLAND; 4])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            wins(THEM),
        ]),
    Scenario::new("Lich's Mirror replaces the loss from a failed draw once")
        .interaction(&[names::NIGHTS_WHISPER])
        .battlefield(
            P0,
            &[MIRROR, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[names::NIGHTS_WHISPER])
        .library(P0, &[ISLAND])
        .life(P0, 2)
        .actions(&[
            ME.casts(names::NIGHTS_WHISPER),
            Resolve,
            ME.life(20),
            ME.has_cards(Zone::Hand, 7),
            ME.has_cards(Zone::Library, 3),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    // An effect that states the loss, not a state-based action (see CR 104.3e).
    Scenario::new("Lich's Mirror replaces the loss that Immortal Coil states")
        .interaction(&[COIL])
        .battlefield(P0, &[MIRROR, COIL])
        .library(P0, &[ISLAND; 10])
        .life(P0, 5)
        .actions(&[
            stack(1),
            Resolve,
            ME.life(20),
            ME.has_cards(Zone::Hand, 7),
            ME.controls(COIL, 0),
        ]),
    mirror("Lich's Mirror does nothing for a player who can't lose")
        .interaction(&[BOLT, ANGEL])
        .battlefield(P0, &[MIRROR, ANGEL])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(0),
            ME.controls(MIRROR, 1),
        ]),
    // "That player does what Lich's Mirror says instead of losing, and everyone else loses."
    Scenario::new("the controller of Lich's Mirror wins when both players would lose")
        .interaction(&[names::FLAME_RIFT])
        .life(P0, 4)
        .life(P1, 4)
        .battlefield(P0, &[MIRROR])
        .library(P0, &[ISLAND; 10])
        .battlefield(P1, &[MOUNTAIN; 2])
        .hand(P1, &[names::FLAME_RIFT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[THEM.casts(names::FLAME_RIFT), Resolve, wins(ME)]),
    mirror("one of two Lich's Mirrors replaces a loss, and both are shuffled away")
        .battlefield(P0, &[MIRROR, MIRROR])
        // A second spell to cast, so the game stops before your next draw.
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.picks(MIRROR),
            ME.life(20),
            ME.has_cards(Zone::Hand, 7),
            ME.has_cards(Zone::Library, 5),
        ]),
];

/// You control Immortal Coil, and the opponent has Lightning Bolt and its mana on their turn.
const fn coil(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[BOLT])
        .battlefield(P0, &[COIL])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
}

/// "If damage would be dealt to you, prevent that damage. Exile a card from your graveyard for each
/// 1 damage prevented this way." and "When there are no cards in your graveyard, you lose the game."
const COILED: &[Scenario] = &[
    coil("you choose the cards that Immortal Coil exiles for damage")
        .graveyard(P0, &[BEARS, GIANT, ISLAND, SWAMP])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.picks(BEARS),
            ME.picks(ISLAND),
            ME.picks(SWAMP),
            ME.life(20),
            ME.has(Zone::Graveyard, GIANT, 1),
            ME.has_cards(Zone::Graveyard, 1),
            ME.has_cards(Zone::Exile, 3),
            stack(0),
        ]),
    // "Immortal Coil prevents all 5 damage and exiles all the cards in your graveyard." Then its
    // last ability triggers once for the empty graveyard (see CR 603.8).
    coil("Immortal Coil prevents more damage than there are cards, and then you lose")
        .graveyard(P0, &[BEARS, GIANT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Exile, 2),
            stack(1),
            Resolve,
            wins(THEM),
        ]),
    coil("two Immortal Coils exile cards for the damage once")
        .battlefield(P0, &[COIL, COIL])
        .graveyard(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.has_cards(Zone::Graveyard, 2),
        ]),
    // No damage was "prevented this way", so no card is exiled for it (see CR 615.12).
    coil("Immortal Coil exiles nothing for damage that can't be prevented")
        .interaction(&[BOLT, LEYLINE])
        .battlefield(P1, &[MOUNTAIN, LEYLINE])
        .graveyard(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
            ME.has_cards(Zone::Graveyard, 4),
        ]),
    // A mana ability uses no stack, and the choice is asked all the same.
    Scenario::new("you choose the card exiled for the damage of your own mana ability")
        .interaction(&[names::LLANOWAR_WASTES, names::LLANOWAR_ELVES])
        .battlefield(P0, &[COIL, names::LLANOWAR_WASTES])
        .hand(P0, &[names::LLANOWAR_ELVES])
        .graveyard(P0, &[BEARS, GIANT])
        .actions(&[
            ME.casts(names::LLANOWAR_ELVES),
            ME.picks(GIANT),
            Resolve,
            ME.life(20),
            ME.has(Zone::Exile, GIANT, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(names::LLANOWAR_ELVES, 1),
        ]),
    Scenario::new("Immortal Coil counts the damage of two attackers as one total")
        .battlefield(P0, &[COIL])
        .graveyard(P0, &[ISLAND; 7])
        .battlefield(P1, &[BEARS, GIANT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(GIANT),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            ME.has_cards(Zone::Graveyard, 2),
        ]),
];

/// Whether `player` can cast `card` from their hand.
const fn castable(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Hand,
        card,
        available,
    })
}

/// "Each player who has cast a nonartifact spell this turn can't cast additional nonartifact
/// spells."
const CAPPED: &[Scenario] = &[
    Scenario::new("Ethersworn Canonist stops a second nonartifact spell and no artifact spell")
        .interaction(&[BOLT, RING, names::DARKSTEEL_RELIC])
        .battlefield(P1, &[CANONIST])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[RING, BOLT, BOLT, names::DARKSTEEL_RELIC])
        .actions(&[
            ME.casts(RING),
            Resolve,
            castable(ME, BOLT, true),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            castable(ME, BOLT, false),
            ME.casts(names::DARKSTEEL_RELIC),
            Resolve,
            ME.controls(names::DARKSTEEL_RELIC, 1),
        ]),
    // "Ethersworn Canonist takes into account spells that were cast earlier in the turn."
    Scenario::new("Ethersworn Canonist counts a spell cast before it entered, and is an artifact")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, PLAINS, PLAINS])
        .hand(P0, &[BOLT, BOLT, CANONIST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(CANONIST),
            Resolve,
            castable(ME, BOLT, false),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SPECIMENS, TAKEN),
    (MIRROR, REFLECTED),
    (COIL, COILED),
    (CANONIST, CAPPED),
];
