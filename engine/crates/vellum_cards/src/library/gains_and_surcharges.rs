//! A cast that costs more for flash, life gained plus 1, copies for each instant and sorcery cast
//! before, counters for each permanent already there, a permanent card other than the one
//! sacrificed, a loss of life each opponent may avoid, and bonuses while attacking.

use vellum_card::CounterKind;
use vellum_engine::card::ManaColor;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const HARBINGER: &str = names::HARBINGER_OF_THE_TIDES;
const TETHER: &str = names::MYSTICAL_TETHER;
const VITALITY: &str = names::ANGEL_OF_VITALITY;
const STORM: &str = names::THOUSAND_YEAR_STORM;
const GIADA: &str = names::GIADA_FONT_OF_HOPE;
const BREW: &str = names::DEADLY_BREW;
const ARTIST: &str = names::PERFORATING_ARTIST;
const VENTMAW: &str = names::SAVAGE_VENTMAW;
const ETALI: &str = names::ETALI_PRIMAL_STORM;
const ORIFLAMME: &str = names::GOBLIN_ORIFLAMME;
const CORSAIR: &str = names::KITESAIL_CORSAIR;
const TROUBLEMAKERS: &str = names::CROSSWAY_TROUBLEMAKERS;
const PASSAGE: &str = names::WHITESUNS_PASSAGE;
const CRYSTAL: &str = names::THE_WIND_CRYSTAL;
const STRIKE: &str = names::LIGHTNING_STRIKE;
const COUNTER: &str = names::COUNTERSPELL;
const SEGOVIAN: &str = names::SEGOVIAN_ANGEL;
const PAST: &str = names::RAISE_THE_PAST;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const CONFISCATE: &str = names::CONFISCATE;
const GIANT: &str = names::HILL_GIANT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const DISENCHANT: &str = names::DISENCHANT;
const ORNITHOPTER: &str = crate::props::COLORLESS_CREATURE.card;

/// "You may cast this spell as though it had flash if you pay {2} more to cast it."
/// ([CR 601.3c](https://yawgatog.com/resources/magic-rules/#R6013c)). The {2} is paid only when
/// the spell needs the flash.
const SURCHARGE: &[Scenario] = &[
    Scenario::new("Harbinger of the Tides costs {2} more on the other player's turn")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[HARBINGER])
        // The other player can still act, so the turn doesn't move on before the end is compared.
        .interaction(&[STRIKE])
        .battlefield(P1, &[BEARS, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[STRIKE])
        .actions(&[
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(BEARS),
            THEM.passes(),
            Action::Cast {
                player: P0,
                card: HARBINGER,
                face: vellum_card::FaceIx::FRONT,
                costs: vellum_card::Castings::only(0),
            },
            Resolve,
            Resolve,
            ME.yes(),
            THEM.has(Zone::Hand, BEARS, 1),
            ME.tapped(ISLAND, 4),
        ]),
    Scenario::new("Harbinger of the Tides costs only {U}{U} in its caster's main phase")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[HARBINGER])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .actions(&[
            ME.casts(HARBINGER),
            ME.tapped(ISLAND, 2),
            Resolve,
            Resolve,
            ME.no(),
            THEM.controls(BEARS, 1),
        ]),
];

/// The same option on an enchantment, whose ability then exiles a permanent until it leaves. Where
/// it left first ([CR 610.3b](https://yawgatog.com/resources/magic-rules/#R6103b)): "the specified
/// event has already occurred before that one-shot effect would occur but after that ability
/// triggered, the object doesn't move."
const TETHERED: &[Scenario] = &[
    Scenario::new("Mystical Tether costs {4}{W} on the other player's turn")
        .interaction(&[DISENCHANT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[TETHER])
        .battlefield(P1, &[BEARS, PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            Action::Cast {
                player: P0,
                card: TETHER,
                face: vellum_card::FaceIx::FRONT,
                costs: vellum_card::Castings::only(0),
            },
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.casts(DISENCHANT),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.tapped(PLAINS, 5),
        ]),
    Scenario::new("Mystical Tether costs only {2}{W} in its caster's main phase")
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[TETHER])
        .battlefield(P1, &[ORNITHOPTER])
        .actions(&[
            ME.casts(TETHER),
            ME.tapped(PLAINS, 3),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, ORNITHOPTER, 1),
        ]),
    Scenario::new("Mystical Tether that leaves before its ability resolves exiles nothing")
        .interaction(&[DISENCHANT, STRIKE])
        // Its controller can still act, so nothing resolves without being asked.
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[TETHER, STRIKE])
        .battlefield(P1, &[BEARS, PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.casts(TETHER),
            Resolve,
            ME.passes(),
            THEM.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, TETHER, 1),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
];

/// "If you would gain life, you gain that much life plus 1 instead." With a doubling, the player
/// gaining the life chooses the order ([CR 616.1](https://yawgatog.com/resources/magic-rules/#R6161)):
/// "the affected player chooses one to apply".
const PLUS_ONE: &[Scenario] = &[
    Scenario::new("Two Angels of Vitality add 2 to one life gain")
        .interaction(&[PASSAGE])
        .battlefield(P0, &[VITALITY, VITALITY, PLAINS, PLAINS])
        .hand(P0, &[PASSAGE])
        .actions(&[
            ME.casts(PASSAGE),
            Resolve,
            ME.life(27),
            ME.pt(VITALITY, 4, 4),
        ]),
    Scenario::new("Life is doubled after Angel of Vitality adds to it")
        .interaction(&[PASSAGE, CRYSTAL])
        .battlefield(P0, &[VITALITY, CRYSTAL, PLAINS, PLAINS])
        .hand(P0, &[PASSAGE])
        .actions(&[ME.casts(PASSAGE), Resolve, ME.picks(VITALITY), ME.life(32)]),
    Scenario::new("Angel of Vitality adds to a life gain already doubled")
        .interaction(&[PASSAGE, CRYSTAL])
        .battlefield(P0, &[VITALITY, CRYSTAL, PLAINS, PLAINS])
        .hand(P0, &[PASSAGE])
        .actions(&[ME.casts(PASSAGE), Resolve, ME.picks(CRYSTAL), ME.life(31)]),
];

/// "Copy it for each other instant and sorcery spell you've cast before it this turn." The
/// opponent's spells, creature spells and copies ([CR 707.10]) are not counted, and a countered
/// spell is.
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
const OWN_SPELLS: &[Scenario] = &[
    Scenario::new("Thousand-Year Storm counts your instants, not the other player's or creatures")
        .interaction(&[STRIKE])
        .battlefield(
            P0,
            &[
                STORM,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[BEARS, STRIKE, STRIKE])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[STRIKE])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(STRIKE),
            THEM.targets_player(ME),
            Resolve,
            ME.casts(STRIKE),
            ME.targets_player(THEM),
            // No spell of yours came before it, so its trigger makes no copy.
            Resolve,
            Resolve,
            THEM.life(17),
            ME.casts(STRIKE),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(11),
        ]),
    Scenario::new("Thousand-Year Storm counts a countered spell and copies one")
        .interaction(&[STRIKE])
        .battlefield(P0, &[STORM, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[STRIKE, STRIKE])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            THEM.casts(COUNTER),
            Resolve,
            THEM.life(20),
            ME.casts(STRIKE),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
        ]),
];

/// "Each other Angel you control enters with an additional +1/+1 counter on it for each Angel you
/// already control." Angels that enter together are not there yet for each other
/// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)).
const ALREADY_CONTROLLED: &[Scenario] = &[
    Scenario::new("Giada, Font of Hope counts herself and the Angels before")
        .interaction(&[SEGOVIAN])
        .battlefield(P0, &[GIADA, PLAINS, PLAINS])
        .hand(P0, &[SEGOVIAN])
        .actions(&[
            ME.casts(SEGOVIAN),
            Resolve,
            ME.counters(SEGOVIAN, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Angels that enter together each get one counter from Giada")
        .interaction(&[SEGOVIAN, PAST])
        .battlefield(P0, &[GIADA, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[PAST])
        .graveyard(P0, &[SEGOVIAN, SEGOVIAN])
        .actions(&[
            ME.casts(PAST),
            Resolve,
            ME.controls(SEGOVIAN, 2),
            ME.pt(SEGOVIAN, 2, 2),
        ]),
];

/// "You may return another permanent card from your graveyard to your hand": only the permanent
/// you sacrificed is ruled out. Yours that the other player sacrificed may be returned.
const ANOTHER_CARD: &[Scenario] = &[
    Scenario::new("Deadly Brew returns your card that the other player sacrificed")
        .interaction(&[ELVES, CONFISCATE, GIANT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BEARS, ELVES, GIANT, names::SWAMP, names::FOREST])
        .hand(P0, &[BREW])
        .graveyard(P0, &[ISLAND])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .battlefield(P1, &[GIANT, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[CONFISCATE])
        .actions(&[
            THEM.casts(CONFISCATE),
            THEM.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(BREW),
            Resolve,
            ME.picks(ELVES),
            THEM.picks(BEARS),
            ME.has(Zone::Graveyard, ELVES, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            // The Elves you sacrificed are not offered, and the Bears the other player did are.
            ME.yes(),
            ME.picks(BEARS),
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("Deadly Brew can't return the permanent you sacrificed")
        .interaction(&[ELVES, GIANT])
        .battlefield(P0, &[BEARS, GIANT, names::SWAMP, names::FOREST])
        .graveyard(P0, &[ELVES, ISLAND])
        .hand(P0, &[BREW])
        .actions(&[
            ME.casts(BREW),
            Resolve,
            ME.picks(BEARS),
            ME.yes(),
            ME.picks(ELVES),
            ME.has(Zone::Hand, ELVES, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// "Each opponent loses 3 life unless that player sacrifices a nonland permanent of their choice or
/// discards a card."
const UNLESS: &[Scenario] = &[
    RAID.titled("The other player sacrifices a creature and loses no life to Perforating Artist")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ARTIST),
            advance_to(1, TurnStep::End),
            THEM.life(17),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.life(17),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    RAID.titled("The other player keeps a creature and loses 3 life to Perforating Artist")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ARTIST),
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.done_picking(),
            THEM.life(14),
            THEM.controls(BEARS, 1),
        ]),
];

const RAID: Scenario = Scenario::setup()
    .battlefield(P0, &[ARTIST])
    .permanents(P1, &[Permanent::new(BEARS).tapped()]);

/// Kept mana of two colors lasts as long as the turn does.
const TWO_COLORS_KEPT: &[Scenario] =
    &[
        Scenario::new("Savage Ventmaw's red and green mana lasts past combat until the turn ends")
            .battlefield(P0, &[VENTMAW])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VENTMAW),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                advance_to(1, TurnStep::End),
                ME.mana(ManaColor::Red, 3),
                ME.mana(ManaColor::Green, 3),
                advance_to(2, TurnStep::Upkeep),
                ME.mana(ManaColor::Red, 0),
                ME.mana(ManaColor::Green, 0),
            ]),
    ];

/// "You may cast any number of spells from among those cards": the top card of each library, and a
/// land among them stays in exile.
const FROM_EACH_LIBRARY: &[Scenario] = &[Scenario::new(
    "Etali, Primal Storm casts the other player's card and leaves a land in exile",
)
.interaction(&[STRIKE])
.battlefield(P0, &[ETALI])
.library(P0, &[ISLAND, ISLAND])
.library(P1, &[STRIKE, ISLAND])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(ETALI),
    advance_to(1, TurnStep::DeclareAttackers),
    Resolve,
    ME.chooses(DecisionKind::CastOffer, STRIKE),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(17),
    ME.has(Zone::Exile, ISLAND, 1),
    THEM.has(Zone::Graveyard, STRIKE, 1),
])];

/// A bonus "as long as it's attacking", or of "attacking [creatures] you control", ends as combat
/// does ([CR 508.1k](https://yawgatog.com/resources/magic-rules/#R5081k)): "It remains an attacking
/// creature until it's removed from combat or the combat phase ends, whichever comes first."
const ONE_GETS: &[Scenario] = &[Scenario::new("Goblin Oriflamme's bonus ends with combat")
    .battlefield(P0, &[ORIFLAMME, BEARS])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.pt(BEARS, 2, 2),
        ME.passes(),
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::DeclareAttackers),
        ME.pt(BEARS, 3, 2),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(17),
        ME.pt(BEARS, 2, 2),
    ])];

const FLIES_WHILE_ATTACKING: &[Scenario] = &[
    Scenario::new("Kitesail Corsair can't be blocked by a creature on the ground")
        .battlefield(P0, &[CORSAIR])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CORSAIR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Kitesail Corsair has no flying as it blocks")
        .interaction(&[SEGOVIAN])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[CORSAIR])
        .battlefield(P1, &[SEGOVIAN])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(SEGOVIAN),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(19),
        ]),
];

const VAMPIRES_GAIN: &[Scenario] =
    &[
        Scenario::new("Crossway Troublemakers has lifelink only while it attacks")
            .battlefield(P0, &[TROUBLEMAKERS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TROUBLEMAKERS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
                ME.life(25),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (HARBINGER, SURCHARGE),
    (TETHER, TETHERED),
    (VITALITY, PLUS_ONE),
    (STORM, OWN_SPELLS),
    (GIADA, ALREADY_CONTROLLED),
    (BREW, ANOTHER_CARD),
    (ARTIST, UNLESS),
    (VENTMAW, TWO_COLORS_KEPT),
    (ETALI, FROM_EACH_LIBRARY),
    (ORIFLAMME, ONE_GETS),
    (CORSAIR, FLIES_WHILE_ATTACKING),
    (TROUBLEMAKERS, VAMPIRES_GAIN),
];
