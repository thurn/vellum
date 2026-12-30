//! Costs and mana with a limit on what pays for what: flash bought by tapping creatures
//! ([`vellum_card::CastingOption::AdditionalForFlash`]), mana for monocolored spells of the chosen color
//! ([`vellum_card::ManaRestriction::chosen_monocolor`]), an ability paid only with mana of that color
//! ([`vellum_card::Ability::spend_only_mana_of_chosen_color`]), mana for either of two partner
//! commanders, a revealed card's mana value, experience counters that make spells cheaper, and the X
//! of a cycling cost.

use vellum_card::{Castings, Colors, CounterKind, FaceIx, ManaColor};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Scenario};
use vellum_scenario_types::{Counters, GameFormat, ME, Permanent, Resolve, THEM, advance_to};

use crate::names;

const SCOURING: &str = names::TEGWYLLS_SCOURING;
const THRONE: &str = names::THRONE_OF_ELDRAINE;
const CALAMITY: &str = names::CALAMITY_OF_THE_TITANS;
const LOTUS: &str = names::JEWELED_LOTUS;
const MIZZIX: &str = names::MIZZIX_OF_THE_IZMAGNUS;
const MAMMOTH: &str = names::RAMPAGING_WAR_MAMMOTH;

/// A 2/2 with flying.
const DRAKE: &str = names::WIND_DRAKE;
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 2/1 for {1}{R}.
const PIKER: &str = names::GOBLIN_PIKER;
/// A 2/2 for {R/G}{R/G}, red and green, that red mana alone could pay for.
const EMISSARY: &str = names::BURNING_TREE_EMISSARY;
/// A colorless artifact for {2}.
const STONE: &str = names::MIND_STONE;
const RING: &str = names::SOL_RING;
const CAGE: &str = names::GRAFDIGGERS_CAGE;
const RELIC: &str = names::DARKSTEEL_RELIC;
/// "Activated abilities cost {2} more to activate unless they're mana abilities."
const FIELD: &str = names::SUPPRESSION_FIELD;
/// "{2}: This artifact becomes a copy of target artifact, creature, enchantment, or land until end of
/// turn."
const MIRROR: &str = names::MIRAGE_MIRROR;
/// "For each {B} in a cost, you may pay 2 life rather than pay that mana."
const KRRIK: &str = names::KRRIK_SON_OF_YAWGMOTH;
/// A colorless 10/8 for {8}.
const BREAKER: &str = names::BREAKER_OF_ARMIES;
/// A colorless creature for {X}, whose mana value in a hand is 0.
const ENDLESS: &str = names::ENDLESS_ONE;
const JACE: &str = names::JACE_BELEREN;
/// "Discard a card: This creature gets +1/+1 until end of turn ..."
const MONGREL: &str = names::WILD_MONGREL;
/// Partner commanders for {W} and for {3}{U}.
const YOSHIMARU: &str = names::YOSHIMARU_EVER_FAITHFUL;
const SIANI: &str = names::SIANI_EYE_OF_THE_STORM;
/// The commander of the other two players.
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const SHOCK: &str = names::SHOCK;
/// "Lava Axe deals 5 damage to target player or planeswalker.", for {4}{R}.
const AXE: &str = names::LAVA_AXE;
const BLAZE: &str = names::BLAZE;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const WASTES: &str = names::WASTES;
const ROGUE: &str = "Faerie Rogue Token";

const fn can_cast(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

const THEIR_TURN: Scenario = Scenario::setup()
    .at(1, P1, TurnStep::PrecombatMain)
    .hand(P0, &[SCOURING]);

/// "You may cast this spell as though it had flash by tapping three untapped creatures you control
/// with flying in addition to paying its other costs."
const FLASH_BY_TAPPING: &[Scenario] = &[
    THEIR_TURN
        .titled("Three tapped fliers let Tegwyll's Scouring be cast in an opponent's turn")
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, DRAKE, DRAKE, DRAKE, BEARS,
            ],
        )
        // An opponent who could respond keeps the spell on the stack.
        .interaction(&[SHOCK])
        .hand(P1, &[SHOCK])
        .battlefield(P1, &[PIKER, MOUNTAIN])
        .actions(&[
            THEM.passes(),
            Action::Cast {
                player: P0,
                card: SCOURING,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.tapped(DRAKE, 3),
            ME.tapped(BEARS, 0),
            ME.tapped(SWAMP, 6),
            Resolve,
            ME.controls(DRAKE, 0),
            THEM.controls(PIKER, 0),
            ME.controls(ROGUE, 3),
        ]),
    THEIR_TURN
        .titled("Two fliers and a creature without flying don't buy flash")
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, DRAKE, DRAKE, BEARS, MOUNTAIN,
            ],
        )
        // The instant that can be cast is why the player gets priority at all.
        .interaction(&[SHOCK])
        .hand(P0, &[SCOURING, SHOCK])
        .battlefield(P1, &[DRAKE])
        .actions(&[
            can_cast(Zone::Hand, SHOCK, true),
            can_cast(Zone::Hand, SCOURING, false),
        ]),
    Scenario::new("Tegwyll's Scouring taps no creature in its caster's main phase")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[SCOURING])
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, DRAKE, DRAKE, DRAKE,
            ],
        )
        .actions(&[
            ME.casts(SCOURING),
            ME.tapped(DRAKE, 0),
            Resolve,
            ME.controls(ROGUE, 3),
        ]),
];

const THRONE_ENTERS: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PrecombatMain)
    .hand(P0, &[THRONE]);

/// "{T}: Add four mana of the chosen color. Spend this mana only to cast monocolored spells of that
/// color."
const MONOCOLORED_SPELLS: &[Scenario] = &[
    THRONE_ENTERS
        .titled("Red mana of Throne of Eldraine casts a red spell and no multicolored one")
        .interaction(&[EMISSARY, STONE])
        .hand(P0, &[THRONE, PIKER, EMISSARY, STONE])
        .battlefield(P0, &[ISLAND; 5])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.activates(THRONE, 1),
            ME.mana(ManaColor::Red, 4),
            can_cast(Zone::Hand, EMISSARY, false),
            can_cast(Zone::Hand, STONE, false),
            ME.casts(PIKER),
            ME.mana(ManaColor::Red, 2),
            Resolve,
            ME.controls(PIKER, 1),
        ]),
    // It "refers only to a choice made as a result of the first ability", and the copy made none.
    Scenario::new("A copy of Throne of Eldraine that chose no color can't draw cards")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                MIRROR, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[THRONE])
        .interaction(&[MIRROR])
        .actions(&[
            ME.activates(MIRROR, 0),
            ME.targets(THRONE),
            Resolve,
            Action::assert(Assertion::ActivationAvailable {
                player: P0,
                card: MIRROR,
                available: false,
            }),
        ]),
];

const fn draw_available(available: bool) -> Action {
    Action::assert(Assertion::ActivationAvailable {
        player: P0,
        card: THRONE,
        available,
    })
}

/// The caster's next turn, when the lands that paid for Throne of Eldraine have untapped.
const NEXT_TURN: Action = advance_to(3, TurnStep::PrecombatMain);

/// "{3}, {T}: Draw two cards. Spend only mana of the chosen color to activate this ability."
const CHOSEN_COLOR_ONLY: &[Scenario] = &[
    THRONE_ENTERS
        .titled("Throne of Eldraine draws two cards for three mana of the chosen color")
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_color(Colors::RED),
            NEXT_TURN,
            ME.has_cards(Zone::Hand, 1),
            ME.activates(THRONE, 2),
            ME.tapped(MOUNTAIN, 3),
            ME.tapped(ISLAND, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    THRONE_ENTERS
        .titled("Two mana of the chosen color and three others don't pay for the draw")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_color(Colors::RED),
            NEXT_TURN,
            draw_available(false),
        ]),
    THRONE_ENTERS
        .titled("What raises the cost of the draw is paid with the chosen color too")
        .interaction(&[FIELD])
        .battlefield(P0, &[ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[FIELD])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_color(Colors::RED),
            NEXT_TURN,
            draw_available(false),
        ]),
    THRONE_ENTERS
        .titled("Five mana of the chosen color pay for the draw and the {2} it costs more")
        .interaction(&[FIELD])
        .battlefield(P0, &[MOUNTAIN; 5])
        .battlefield(P1, &[FIELD])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_color(Colors::RED),
            NEXT_TURN,
            ME.activates(THRONE, 2),
            ME.tapped(MOUNTAIN, 5),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
];

/// Tapped, so that it can't attack in the first turn.
const TAPPED_KRRIK: Permanent = Permanent::new(KRRIK).tapped();

/// {3} has no {B} in it, though only black mana may pay for it.
const NO_LIFE_FOR_GENERIC: &[Scenario] = &[
    THRONE_ENTERS
        .titled("Life pays for none of the {3} that only mana of the chosen black may pay for")
        .interaction(&[KRRIK])
        .permanents(P0, &[TAPPED_KRRIK])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, SWAMP, SWAMP])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_color(Colors::BLACK),
            NEXT_TURN,
            draw_available(false),
        ]),
    THRONE_ENTERS
        .titled("Three black mana pay for the draw and no life is asked for")
        .interaction(&[KRRIK])
        .permanents(P0, &[TAPPED_KRRIK])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP, SWAMP])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[PLAINS; 5])
        .actions(&[
            ME.casts(THRONE),
            Resolve,
            ME.chooses_color(Colors::BLACK),
            NEXT_TURN,
            ME.activates(THRONE, 2),
            ME.tapped(SWAMP, 3),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
            ME.life(20),
        ]),
];

/// "Exile each creature and planeswalker with mana value less than the revealed card's mana value."
const REVEALED_MANA_VALUE: &[Scenario] = &[
    Scenario::new("Calamity of the Titans spares a creature of the revealed card's mana value")
        .interaction(&[BREAKER, RELIC, JACE])
        .battlefield(
            P0,
            &[WASTES, WASTES, WASTES, WASTES, WASTES, WASTES, BEARS, RELIC],
        )
        .hand(P0, &[CALAMITY, BREAKER])
        .battlefield(P1, &[BREAKER, PIKER, JACE])
        .actions(&[
            ME.casts(CALAMITY),
            Resolve,
            ME.has(Zone::Hand, BREAKER, 1),
            ME.has(Zone::Exile, BEARS, 1),
            ME.controls(RELIC, 1),
            THEM.has(Zone::Exile, PIKER, 1),
            THEM.has(Zone::Exile, JACE, 1),
            THEM.controls(BREAKER, 1),
        ]),
    Scenario::new("Calamity of the Titans exiles nothing for a revealed card that costs {X}")
        .interaction(&[ENDLESS])
        .battlefield(P0, &[WASTES, WASTES, WASTES, WASTES, WASTES, WASTES, BEARS])
        .hand(P0, &[CALAMITY, ENDLESS])
        .battlefield(P1, &[PIKER])
        .actions(&[
            ME.casts(CALAMITY),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(PIKER, 1),
        ]),
    Scenario::new("Calamity of the Titans uses the revealed card's last mana value in the hand")
        .interaction(&[BREAKER, MONGREL])
        .battlefield(P0, &[WASTES, WASTES, WASTES, WASTES, WASTES, WASTES, MONGREL])
        .hand(P0, &[CALAMITY, BREAKER])
        .battlefield(P1, &[PIKER])
        .actions(&[
            ME.casts(CALAMITY),
            ME.activates(MONGREL, 0),
            ME.has(Zone::Graveyard, BREAKER, 1),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            Resolve,
            ME.has(Zone::Exile, MONGREL, 1),
            THEM.has(Zone::Exile, PIKER, 1),
        ]),
    Scenario::new("Calamity of the Titans can't be cast without a colorless creature card")
        .interaction(&[STONE])
        .battlefield(P0, &[WASTES; 6])
        .hand(P0, &[CALAMITY, PIKER, STONE])
        .actions(&[can_cast(Zone::Hand, CALAMITY, false)]),
];

/// "{T}, Sacrifice this artifact: Add three mana of any one color. Spend this mana only to cast your
/// commander."
const EITHER_COMMANDER: &[Scenario] = &[
    Scenario::new("Jeweled Lotus pays for both of a player's partner commanders and nothing else")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[YOSHIMARU, SIANI, REKI])
        .command_zone(P0, &[YOSHIMARU, SIANI])
        .command_zone(P1, &[REKI])
        .command_zone(P2, &[REKI])
        .library(P0, &[PLAINS; 8])
        .library(P1, &[PLAINS; 8])
        .library(P2, &[PLAINS; 8])
        .hand(P0, &[names::SAVANNAH_LIONS])
        .battlefield(P0, &[LOTUS, ISLAND, ISLAND])
        .actions(&[
            can_cast(Zone::Hand, names::SAVANNAH_LIONS, false),
            ME.casts(YOSHIMARU),
            ME.has(Zone::Graveyard, LOTUS, 1),
            can_cast(Zone::Hand, names::SAVANNAH_LIONS, false),
            Resolve,
            ME.mana(ManaColor::White, 2),
            ME.casts(SIANI),
            ME.mana(ManaColor::White, 0),
            Resolve,
            ME.controls(SIANI, 1),
        ]),
];

const fn experience(count: u8) -> Counters {
    Counters {
        kind: CounterKind::Experience,
        count,
    }
}

/// "Whenever you cast an instant or sorcery spell with mana value greater than the number of
/// experience counters you have, you get an experience counter."
const EXPERIENCED: &[Scenario] = &[
    Scenario::new("Mizzix of the Izmagnus gives no counter for a spell of an equal mana value")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MIZZIX, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHOCK, SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            ME.player_counters(CounterKind::Experience, 1),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            // No trigger is above the spell, whose {R} no counter reduces.
            ME.tapped(MOUNTAIN, 2),
            Resolve,
            ME.player_counters(CounterKind::Experience, 1),
            THEM.life(16),
        ]),
    Scenario::new("X counts for Mizzix of the Izmagnus and each counter takes {1} off its cost")
        .interaction(&[BLAZE])
        .battlefield(P0, &[MIZZIX, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[experience(2)])
        .hand(P0, &[BLAZE])
        .actions(&[
            ME.casts(BLAZE),
            ME.x(3),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 2),
            Resolve,
            ME.player_counters(CounterKind::Experience, 3),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("An opponent's sorcery costs its full {4}{R} and gives no experience counter")
        .interaction(&[AXE])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MIZZIX])
        .player_counters(P0, &[experience(2)])
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P1, &[AXE])
        .actions(&[
            THEM.casts(AXE),
            THEM.targets_player(ME),
            THEM.tapped(MOUNTAIN, 5),
            Resolve,
            ME.player_counters(CounterKind::Experience, 2),
            ME.life(15),
        ]),
];

/// "When you cycle this card, destroy up to X target artifacts."
const CYCLED_WITH_X: &[Scenario] = &[
    Scenario::new("Rampaging War Mammoth cycled with an X of 2 destroys two artifacts")
        .interaction(&[STONE, RING, CAGE])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[MAMMOTH])
        .battlefield(P1, &[STONE, RING, CAGE])
        .actions(&[
            ME.activates(MAMMOTH, 0),
            ME.x(2),
            ME.target_count(2),
            ME.targets(STONE),
            ME.targets(RING),
            Resolve,
            THEM.has(Zone::Graveyard, STONE, 1),
            THEM.has(Zone::Graveyard, RING, 1),
            THEM.controls(CAGE, 1),
            ME.has_cards(Zone::Hand, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A Rampaging War Mammoth in the graveyard ignores another one being cycled")
        .interaction(&[STONE, RING])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[MAMMOTH])
        .graveyard(P0, &[MAMMOTH])
        .battlefield(P1, &[STONE, RING])
        .actions(&[
            ME.activates(MAMMOTH, 0),
            ME.x(1),
            ME.target_count(1),
            ME.targets(STONE),
            Resolve,
            THEM.has(Zone::Graveyard, STONE, 1),
            Resolve,
            THEM.controls(RING, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Rampaging War Mammoth cycled with an X of 0 destroys nothing and draws")
        .interaction(&[STONE])
        .battlefield(P0, &[MOUNTAIN; 3])
        .hand(P0, &[MAMMOTH])
        .battlefield(P1, &[STONE])
        .actions(&[
            ME.activates(MAMMOTH, 0),
            Resolve,
            THEM.controls(STONE, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SCOURING, FLASH_BY_TAPPING),
    (THRONE, MONOCOLORED_SPELLS),
    (THRONE, CHOSEN_COLOR_ONLY),
    (THRONE, NO_LIFE_FOR_GENERIC),
    (CALAMITY, REVEALED_MANA_VALUE),
    (LOTUS, EITHER_COMMANDER),
    (MIZZIX, EXPERIENCED),
    (MAMMOTH, CYCLED_WITH_X),
];
