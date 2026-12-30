//! Boards that put a choice to the human.

use vellum_card_names::names::{
    AANGS_ICEBERG, ABHORRENT_OCULUS, ACCUMULATED_KNOWLEDGE, ACERERAK_THE_ARCHLICH, ACT_OF_TREASON,
    AJANI_NACATL_PARIAH, AUGUR_OF_AUTUMN, BRUNA_THE_FADING_LIGHT, CAVES_OF_CHAOS_ADVENTURER,
    COUNTERSPELL, CURATOR_OF_DESTINIES, CURRENCY_CONVERTER, DAMN, DARK_MATTER_MANIPULATOR,
    DARK_RITUAL, DAUTHI_VOIDWALKER, DEMONIC_TUTOR, DOOMSDAY, DURESS, ELITE_SPELLBINDER,
    FINALE_OF_PROMISE, FLOODFARM_VERGE, FLUX_CHANNELER, FOREST, FORTRESS_KIN_GUARD, GET_LOST,
    GIANT_GROWTH, GISELA_THE_BROKEN_BLADE, GRIZZLY_BEARS, INVADE_THE_CITY, ISLAND,
    JACE_THE_MIND_SCULPTOR, JACE_VRYNS_PRODIGY, JADELIGHT_RANGER, KABIRA_OUTRIDER, LAVA_SPIKE,
    LIFE_AND_LIMB, LIGHTNING_BOLT, LLANOWAR_ELVES, MALCOLM_ALLURING_SCOUNDREL, MANA_CRYPT,
    MANA_DRAIN, MANA_TITHE, MIND_TWIST, MISHRAS_BAUBLE, MOTHER_OF_RUNES, MOUNTAIN,
    NARSET_PARTER_OF_VEILS, NIGHTSHADE_ASSASSIN, OUST, PAINTERS_SERVANT, PLAINS, PREDICT,
    RAISE_THE_ALARM, REPRIEVE, SEACHROME_COAST, SEASON_OF_LOSS, SEASON_OF_THE_BURROW,
    SINK_INTO_STUPOR, SNAPCASTER_MAGE, SPARAS_HEADQUARTERS, STAR_WHALE, STOCK_UP, STRIP_MINE,
    SUBTLETY, SUNSET_SABOTEUR, SWAMP, SWIFT_RECONFIGURATION, TEFERI_HERO_OF_DOMINARIA,
    TEFERI_TIME_RAVELER, THE_WANDERING_EMPEROR, THIRST_FOR_DISCOVERY, THOUGHTSEIZE,
    THUNDERTRAP_TRAINER, TIME_SPIRAL, TRINKET_MAGE, TUNDRA, UNDERCITY, VISIONARY_AUGMENTER,
    WARDEN_OF_THE_GROVE, WIBBLY_WOBBLY_TIMEY_WIMEY, WINDS_OF_ABANDON, WORLDGORGER_DRAGON,
    ZADA_HEDRON_GRINDER,
};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, Counters, P0, P1, Permanent, Pick, Scenario};

use super::shorthand::{AJANI_NACATL_AVENGER, ISLAND_, LANDS, MAP_TOKEN, PLAINS_};

const fn revealed_hand(
    name: &'static str,
    spells: &'static [&'static str],
    actions: &'static [Action],
    hand: &'static [&'static str],
) -> Scenario {
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, spells)
        .battlefield(P0, &[SWAMP])
        .hand(P1, hand)
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(actions)
}

/// The five cards that a Curator of Destinies separates, over two more.
const CURATED: &[&str] = &[
    SNAPCASTER_MAGE,
    MANA_DRAIN,
    ISLAND,
    TRINKET_MAGE,
    TUNDRA,
    PLAINS,
    FOREST,
];

/// Boards that put a choice to the human.
pub(super) const CHOICES: &[Scenario] = &[
    Scenario::new("reveal-from-hand")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[NIGHTSHADE_ASSASSIN, DARK_RITUAL, DURESS, ISLAND])
        .battlefield(P0, &[SWAMP; 4])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, NIGHTSHADE_ASSASSIN),
            Action::Resolve,
            super::shorthand::choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
            Action::Resolve,
        ]),
    // The first spell creates a 2/2 Army. It then counts toward the second spell,
    // which puts three more counters on the same Army.
    Scenario::new("amass-twice")
        .at(6, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[ISLAND, MOUNTAIN, PLAINS, ISLAND, MOUNTAIN, PLAINS])
        .graveyard(P1, &[COUNTERSPELL, OUST])
        .hand(P1, &[INVADE_THE_CITY; 2])
        .hand(P0, &[ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P1, INVADE_THE_CITY),
            Action::Resolve,
            Action::cast(P1, INVADE_THE_CITY),
        ]),
    // Suspend Star Whale and borrow the opponent's Bears before choosing time counters.
    Scenario::new("time-travel-mixed")
        .graveyard(P0, &[RAISE_THE_ALARM])
        .at(7, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                ISLAND_,
                ISLAND_,
                ISLAND_,
                ISLAND_,
                ISLAND_,
                ISLAND_,
                Permanent::new(MOUNTAIN),
                Permanent::token("Soldier Token").counters(CounterKind::Time, 1),
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(GRIZZLY_BEARS).counters(CounterKind::Time, 1)],
        )
        .hand(P0, &[STAR_WHALE, ACT_OF_TREASON, WIBBLY_WOBBLY_TIMEY_WIMEY])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, STAR_WHALE, 1),
            Action::cast(P0, ACT_OF_TREASON),
            Action::choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
            Action::Resolve,
            Action::cast(P0, WIBBLY_WOBBLY_TIMEY_WIMEY),
        ]),
    // One pick includes an avatar, a creature, a planeswalker and a land.
    Scenario::new("proliferate-mixed")
        .at(4, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(FLUX_CHANNELER),
                Permanent::new(GRIZZLY_BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(NARSET_PARTER_OF_VEILS).counters(CounterKind::Loyalty, 3),
                ISLAND_.counters(CounterKind::Charge, 1),
            ],
        )
        .player_counters(
            P1,
            &[Counters {
                kind: CounterKind::Poison,
                count: 1,
            }],
        )
        .hand(P0, &[MISHRAS_BAUBLE])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, MISHRAS_BAUBLE)]),
    // No permanent card lies in the graveyard, so the mode that costs three pawprints has no
    // legal target.
    Scenario::new("pawprints-open")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[SEASON_OF_THE_BURROW, ISLAND])
        .library(P0, LANDS)
        .battlefield(P1, &[SNAPCASTER_MAGE, ISLAND, ISLAND])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, SEASON_OF_THE_BURROW)]),
    Scenario::new("pawprints-picked")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[SEASON_OF_THE_BURROW, ISLAND])
        .graveyard(P0, &[LLANOWAR_ELVES])
        .library(P0, LANDS)
        .battlefield(P1, &[SNAPCASTER_MAGE, ISLAND, ISLAND])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, SEASON_OF_THE_BURROW)]),
    // The opponent holds the spell on the stack with one mode chosen five times.
    Scenario::new("pawprints-stack-opponent")
        .at(4, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SNAPCASTER_MAGE, LLANOWAR_ELVES, ISLAND, ISLAND])
        .hand(P0, &[COUNTERSPELL])
        .library(P0, LANDS)
        .battlefield(P1, &[SWAMP; 5])
        .hand(P1, &[SEASON_OF_LOSS])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P1, SEASON_OF_LOSS),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
            Action::answer(P1, DecisionKind::Mode, Pick::Number { n: 0 }),
        ]),
    Scenario::new("void-counter-exile")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[DAUTHI_VOIDWALKER, PLAINS, PLAINS])
        .hand(P0, &[PLAINS, GET_LOST])
        .library(P0, LANDS)
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[DARK_MATTER_MANIPULATOR])
        .exile(P1, &[SNAPCASTER_MAGE])
        .library(
            P1,
            &[
                COUNTERSPELL,
                DEMONIC_TUTOR,
                THUNDERTRAP_TRAINER,
                ISLAND,
                PLAINS,
            ],
        )
        .actions(&[
            Action::cast(P1, DARK_MATTER_MANIPULATOR),
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::PrecombatMain,
            },
        ]),
    // The library is wide enough that the two-zone chooser must scroll its card fan.
    Scenario::new("choice-two-zone-wide")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP; 3])
        .hand(P0, &[DOOMSDAY])
        .graveyard(P0, &[COUNTERSPELL, OUST, PLAINS])
        .library(P0, &[ISLAND; 40])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, DOOMSDAY)]),
    // The Outrider gives itself +3/+3 for a Cleric, a Warrior and a Wizard. Its arrival
    // also gives the Augur three different powers, so Llanowar Elves is castable from the library.
    Scenario::new("party-and-coven")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                MOTHER_OF_RUNES,
                SNAPCASTER_MAGE,
                AUGUR_OF_AUTUMN,
                PLAINS,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .hand(P0, &[KABIRA_OUTRIDER])
        .library(P0, &[LLANOWAR_ELVES, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, KABIRA_OUTRIDER),
            Action::choose(P0, DecisionKind::Target, KABIRA_OUTRIDER),
        ]),
    Scenario::new("choice-library-search")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SNAPCASTER_MAGE, SWAMP, SWAMP])
        .hand(
            P0,
            &[DEMONIC_TUTOR, ISLAND, OUST, STOCK_UP, DAMN, COUNTERSPELL],
        )
        .library(P0, &[ISLAND, COUNTERSPELL, PLAINS, OUST])
        .battlefield(P1, &[THUNDERTRAP_TRAINER, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, DEMONIC_TUTOR)]),
    revealed_hand(
        "revealed-hand",
        &[THOUGHTSEIZE],
        &[
            Action::cast(P0, THOUGHTSEIZE),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        ],
        &[
            ISLAND,
            PLAINS,
            MOUNTAIN,
            OUST,
            REPRIEVE,
            COUNTERSPELL,
            MANA_DRAIN,
        ],
    ),
    revealed_hand(
        "duress-revealed-hand",
        &[DURESS],
        &[
            Action::cast(P0, DURESS),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        ],
        &[FOREST, ISLAND, THUNDERTRAP_TRAINER, OUST, COUNTERSPELL],
    ),
    Scenario::new("choice-x-wide")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[MIND_TWIST])
        .battlefield(P0, &[SWAMP; 11])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, MIND_TWIST)]),
    Scenario::new("random-discard-three")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[MIND_TWIST])
        .battlefield(P0, &[SWAMP; 11])
        .hand(P1, &[ISLAND, PLAINS, OUST, REPRIEVE, COUNTERSPELL])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, MIND_TWIST),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 3 }),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        ]),
    // Aang's Iceberg is all the human uses; both players have cards in every pile, and the
    // human a hand to fan out and a creature that may attack.
    Scenario::new("choice-scry")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(AANGS_ICEBERG),
                Permanent::new(SNAPCASTER_MAGE),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
                Permanent::new(ISLAND),
            ],
        )
        .hand(
            P0,
            &[
                JACE_THE_MIND_SCULPTOR,
                TEFERI_HERO_OF_DOMINARIA,
                DAMN,
                COUNTERSPELL,
                STOCK_UP,
                THIRST_FOR_DISCOVERY,
            ],
        )
        .graveyard(P0, &[OUST, MANA_DRAIN])
        .exile(P0, &[TIME_SPIRAL])
        .library(P0, &[COUNTERSPELL, ISLAND, PLAINS, ISLAND])
        .permanents(P1, &[Permanent::new(ISLAND), Permanent::new(PLAINS)])
        .graveyard(P1, &[SWIFT_RECONFIGURATION])
        .exile(P1, &[MALCOLM_ALLURING_SCOUNDREL])
        .library(P1, LANDS)
        // Lands pay the waterbend, not the Snapcaster Mage, unasked.
        .actions(&[Action::activate(P0, AANGS_ICEBERG, 1)]),
    // Jace, the Mind Sculptor's brainstorm, putting back two of a full hand.
    Scenario::new("choice-jace")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(JACE_THE_MIND_SCULPTOR),
                PLAINS_,
                ISLAND_,
                ISLAND_,
                PLAINS_,
            ],
        )
        .hand(
            P0,
            &[COUNTERSPELL, TEFERI_TIME_RAVELER, WINDS_OF_ABANDON, PLAINS],
        )
        .library(P0, &[ISLAND, OUST, DAMN, PLAINS, ISLAND, PLAINS])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::activate(P0, JACE_THE_MIND_SCULPTOR, 1)]),
    // Thundertrap Trainer looks at the top four for a spell.
    Scenario::new("choice-look")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, PLAINS_])
        .hand(P0, &[THUNDERTRAP_TRAINER])
        .library(P0, &[ISLAND, COUNTERSPELL, PLAINS, DAMN, ISLAND, PLAINS])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, THUNDERTRAP_TRAINER)]),
    // Mana Tithe on Thundertrap Trainer, with two lands left to pay.
    Scenario::new("choice-pay")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, PLAINS_, PLAINS_])
        .hand(P0, &[THUNDERTRAP_TRAINER])
        .library(P0, LANDS)
        .permanents(P1, &[PLAINS_, ISLAND_])
        .hand(P1, &[MANA_TITHE])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, THUNDERTRAP_TRAINER),
            Action::cast(P1, MANA_TITHE),
        ]),
    // Jace, the Mind Sculptor's three affordable loyalty abilities, and Sink into Stupor both
    // castable and playable as its land face.
    Scenario::new("menu-choices")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(JACE_THE_MIND_SCULPTOR),
                ISLAND_,
                ISLAND_,
                PLAINS_,
            ],
        )
        .hand(P0, &[SINK_INTO_STUPOR, COUNTERSPELL])
        .library(P0, LANDS)
        .permanents(P1, &[Permanent::new(SNAPCASTER_MAGE), ISLAND_, PLAINS_])
        .library(P1, LANDS),
    // Keeping Oust on top gives the second exploration the same card to reveal.
    Scenario::new("choice-explore-twice")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[JADELIGHT_RANGER])
        .library(P0, &[OUST, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, JADELIGHT_RANGER)]),
    // Get Lost destroys one of the human's Elite Spellbinders, leaving them two Maps; one
    // makes the other Spellbinder explore, revealing Oust.
    Scenario::new("choice-explore")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(ELITE_SPELLBINDER),
                Permanent::new(ELITE_SPELLBINDER),
                PLAINS_,
                PLAINS_,
                ISLAND_,
            ],
        )
        .hand(P0, &[GET_LOST])
        .library(P0, &[OUST, ISLAND, PLAINS, ISLAND, PLAINS])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, GET_LOST),
            Action::activate(P0, MAP_TOKEN, 0),
        ]),
    // Jace, Vryn's Prodigy loots: it draws Stock Up, then asks for the discard.
    Scenario::new("choice-loot")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(JACE_VRYNS_PRODIGY), ISLAND_, PLAINS_])
        .hand(P0, &[COUNTERSPELL, OUST])
        .library(P0, &[STOCK_UP, ISLAND, PLAINS, ISLAND, PLAINS])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::activate(P0, JACE_VRYNS_PRODIGY, 0)]),
    // The same with a full hand: eight cards to discard from, as wide as a hand is held,
    // beside the ability that asks on the stack.
    Scenario::new("choice-loot-full")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(JACE_VRYNS_PRODIGY), ISLAND_, PLAINS_])
        .hand(
            P0,
            &[
                COUNTERSPELL,
                OUST,
                DAMN,
                REPRIEVE,
                MANA_DRAIN,
                ISLAND,
                PLAINS,
            ],
        )
        .library(P0, &[STOCK_UP, ISLAND, PLAINS, ISLAND, PLAINS])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::activate(P0, JACE_VRYNS_PRODIGY, 0)]),
    // Time Spiral, paid with Mana Crypt and the human's lands, untaps up to six lands, more
    // than the human has tapped, beside the opponent's tapped and untapped ones.
    Scenario::new("choice-untap")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(MANA_CRYPT),
                ISLAND_,
                ISLAND_,
                ISLAND_,
                PLAINS_,
                PLAINS_,
            ],
        )
        .hand(P0, &[TIME_SPIRAL])
        .library(P0, LANDS)
        .permanents(
            P1,
            &[
                Permanent::new(ISLAND).tapped(),
                Permanent::new(PLAINS).tapped(),
                ISLAND_,
                PLAINS_,
            ],
        )
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, TIME_SPIRAL)]),
    // Teferi, Hero of Dominaria's +1 untaps up to two lands at the end step, of the human's
    // two tapped lands.
    Scenario::new("choice-teferi")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(TEFERI_HERO_OF_DOMINARIA),
                Permanent::new(ISLAND).tapped(),
                Permanent::new(PLAINS).tapped(),
                ISLAND_,
            ],
        )
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::activate(P0, TEFERI_HERO_OF_DOMINARIA, 0)]),
    // Teferi, Hero of Dominaria's +1 untaps up to two lands at the end step, among nine lands
    // of seven names: more than a choice in a graveyard or exile picks where they lie, which
    // once laid the lands out in a tray over the table instead of picking them on it.
    Scenario::new("choice-teferi-lands")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(TEFERI_HERO_OF_DOMINARIA),
                PLAINS_,
                ISLAND_,
                Permanent::new(TUNDRA).tapped(),
                PLAINS_,
                Permanent::new(FLOODFARM_VERGE).tapped(),
                ISLAND_,
                Permanent::new(SPARAS_HEADQUARTERS).tapped(),
                Permanent::new(SEACHROME_COAST).tapped(),
                Permanent::new(STRIP_MINE),
            ],
        )
        .hand(P0, &[COUNTERSPELL])
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::activate(P0, TEFERI_HERO_OF_DOMINARIA, 0)]),
    // Trinket Mage searches for up to one artifact of mana value 1 or less, of two; the smart
    // stops search, as the human knows nothing of their library.
    Scenario::new("choice-search")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, PLAINS_])
        .hand(P0, &[TRINKET_MAGE])
        .library(
            P0,
            &[MANA_CRYPT, ISLAND, CURRENCY_CONVERTER, PLAINS, ISLAND],
        )
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, TRINKET_MAGE)]),
    // The same search with one artifact to find: the tray opens with nothing picked, so taking
    // the only match is still the player's choice.
    Scenario::new("choice-search-one")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, PLAINS_])
        .hand(P0, &[TRINKET_MAGE])
        .library(P0, &[MANA_CRYPT, ISLAND, PLAINS, ISLAND])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, TRINKET_MAGE)]),
    // Predict opens the searchable card-name catalog with a multi-word card name ("Accumulated
    // Knowledge") so prompt entry sizing is checked across all window sizes and font scales.
    Scenario::new("choice-predict")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_])
        .hand(P0, &[PREDICT])
        .library(P0, &[ACCUMULATED_KNOWLEDGE, ISLAND, PLAINS])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, PREDICT),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
        ]),
    // A removal spell at a creature with "Ward—Discard a card.": the discard may be refused.
    Scenario::new("choice-ward-discard")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, ISLAND_])
        .hand(P0, &[SINK_INTO_STUPOR, PLAINS, COUNTERSPELL])
        .library(P0, LANDS)
        .battlefield(P1, &[SUNSET_SABOTEUR])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, SINK_INTO_STUPOR)]),
    // Thirst for Discovery draws three, and the human discards one of two basic lands rather
    // than two cards.
    Scenario::new("choice-thirst")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, PLAINS_])
        .hand(P0, &[THIRST_FOR_DISCOVERY, PLAINS, ISLAND, COUNTERSPELL])
        .library(P0, &[STOCK_UP, OUST, MANA_DRAIN, ISLAND, PLAINS])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, THIRST_FOR_DISCOVERY),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        ]),
    // Thirst for Discovery's discard with eight cards in hand and a card on each of the human's
    // graveyard and exile piles at the bottom left: the fan must leave both piles in full view
    // without a gap of empty table between them and the hand.
    Scenario::new("choice-thirst-crowded")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, PLAINS_])
        .hand(
            P0,
            &[
                THIRST_FOR_DISCOVERY,
                STOCK_UP,
                ABHORRENT_OCULUS,
                THE_WANDERING_EMPEROR,
                JACE_VRYNS_PRODIGY,
                TEFERI_TIME_RAVELER,
            ],
        )
        .graveyard(P0, &[REPRIEVE])
        .exile(P0, &[OUST])
        .library(P0, &[SEACHROME_COAST, PLAINS, ISLAND, ISLAND, PLAINS])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, THIRST_FOR_DISCOVERY),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        ]),
    // The human ends their turn with eight cards in hand, one over the maximum.
    Scenario::new("choice-cleanup")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, PLAINS_])
        .hand(
            P0,
            &[
                COUNTERSPELL,
                OUST,
                MANA_DRAIN,
                STOCK_UP,
                DAMN,
                ISLAND,
                PLAINS,
                REPRIEVE,
            ],
        )
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS),
    // Winds of Abandon with the mana to overload it, whose two ways to be cast are named at
    // different lengths ("Cast Winds of Abandon with overload" and its cost wrap to more
    // lines), and two creatures of the opponent's for it to exile.
    Scenario::new("choice-overload")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[PLAINS_, PLAINS_, PLAINS_, ISLAND_, ISLAND_, ISLAND_])
        .hand(P0, &[WINDS_OF_ABANDON])
        .library(P0, LANDS)
        .permanents(
            P1,
            &[
                Permanent::new(TRINKET_MAGE),
                Permanent::new(SNAPCASTER_MAGE),
                ISLAND_,
            ],
        )
        .library(P1, LANDS),
    // Subtlety with the mana to cast it and blue cards to exile for its evoke cost, whose two
    // ways to be cast open the "Choose One" modal as Winds of Abandon's do.
    Scenario::new("choice-evoke")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, ISLAND_, PLAINS_, PLAINS_])
        .hand(P0, &[SUBTLETY, COUNTERSPELL, JACE_VRYNS_PRODIGY])
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS),
    // Spara's Headquarters in hand with a land still to play and {3} to cycle it: played or
    // cycled, it opens the same "Choose One" modal.
    Scenario::new("choice-cycling")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[ISLAND_, ISLAND_, PLAINS_])
        .hand(P0, &[SPARAS_HEADQUARTERS])
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS),
    // Worldgorger Dragon exiles the human's other permanents, and the opponent destroys it in
    // their upkeep with Get Lost, so its leaves ability returns them all together. Painter's
    // Servant adds a color and Life and Limb sets the Forest's color, both in layer 5, so the
    // order of their timestamps matters and the human picks which enters first.
    Scenario::new("choice-enter-order")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                FOREST,
                PAINTERS_SERVANT,
                LIFE_AND_LIMB,
            ],
        )
        .hand(P0, &[WORLDGORGER_DRAGON])
        .library(P0, LANDS)
        .permanents(P1, &[PLAINS_, PLAINS_, PLAINS_])
        .hand(P1, &[GET_LOST])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, WORLDGORGER_DRAGON),
            Action::AdvanceTo {
                turn: 4,
                step: TurnStep::Upkeep,
            },
            Action::cast(P1, GET_LOST),
        ]),
    // Gisela and Bruna meld into Brisela at the human's first end step, and the human destroys
    // Brisela with Get Lost on their next turn, so both cards go to their graveyard and the
    // human picks the one to put at the bottom.
    Scenario::new("choice-pile-order")
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(GISELA_THE_BROKEN_BLADE),
                Permanent::new(BRUNA_THE_FADING_LIGHT),
                PLAINS_,
                PLAINS_,
            ],
        )
        .hand(P0, &[GET_LOST])
        .library(P0, LANDS)
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, GET_LOST),
        ]),
    // The human casts Lightning Bolt and Lava Spike with Finale of Promise for ten, and picks which
    // of the two spells to copy first.
    Scenario::new("choice-copy-order")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[FINALE_OF_PROMISE])
        .graveyard(P0, &[LIGHTNING_BOLT, LAVA_SPIKE])
        .battlefield(P0, &[MOUNTAIN; 12])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, FINALE_OF_PROMISE),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 10 }),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
            Action::Resolve,
            Action::choose(P0, DecisionKind::CastOffer, LIGHTNING_BOLT),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::choose(P0, DecisionKind::CastOffer, LAVA_SPIKE),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        ]),
    // The human casts Giant Growth on Zada, Hedron Grinder beside three other creatures, and
    // orders the copies for those three.
    Scenario::new("choice-copy-target-order")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                ZADA_HEDRON_GRINDER,
                GRIZZLY_BEARS,
                LLANOWAR_ELVES,
                MOTHER_OF_RUNES,
                FOREST,
                PLAINS,
            ],
        )
        .hand(P0, &[GIANT_GROWTH])
        .library(P0, LANDS)
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, GIANT_GROWTH),
            Action::choose(P0, DecisionKind::Target, ZADA_HEDRON_GRINDER),
            Action::Resolve,
        ]),
    Scenario::new("choose-venture-dungeon")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[ACERERAK_THE_ARCHLICH])
        .battlefield(P0, &[SWAMP; 3])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, ACERERAK_THE_ARCHLICH)]),
    // The human casts Caves of Chaos Adventurer, takes the initiative and enters the
    // Undercity's Secret Entrance. At their next upkeep the initiative ventures again, and the
    // human chooses between Forge and Lost Well.
    Scenario::new("undercity-room")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[CAVES_OF_CHAOS_ADVENTURER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, LANDS)
        .sideboard(P0, &[UNDERCITY])
        .permanents(P1, &[ISLAND_, PLAINS_])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, CAVES_OF_CHAOS_ADVENTURER)]),
    // The same in the opponent's turn: they take the initiative and enter the Undercity, so the
    // human sees their badge and their dungeon.
    Scenario::new("undercity-theirs")
        .at(4, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, PLAINS])
        .library(P0, LANDS)
        .hand(P1, &[CAVES_OF_CHAOS_ADVENTURER])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P1, LANDS)
        .sideboard(P1, &[UNDERCITY])
        .actions(&[Action::cast(P1, CAVES_OF_CHAOS_ADVENTURER)]),
    // The opponent's Ajani, Nacatl Avenger uses its −4, and the human chooses an artifact, a
    // creature and so on to keep among their own permanents, one type at a time.
    Scenario::new("keep-by-type")
        .at(4, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                MANA_CRYPT,
                SNAPCASTER_MAGE,
                JACE_VRYNS_PRODIGY,
                ISLAND,
                PLAINS,
            ],
        )
        .library(P0, LANDS)
        .permanents(
            P1,
            &[Permanent::new(AJANI_NACATL_PARIAH)
                .transformed()
                .counters(CounterKind::Loyalty, 5)],
        )
        .battlefield(P1, &[PLAINS])
        .library(P1, LANDS)
        .actions(&[Action::activate(P1, AJANI_NACATL_AVENGER, 2)]),
    // Fortress Kin-Guard enters and endures 1, so the permanent that endures is the source.
    Scenario::new("endure-one")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[FORTRESS_KIN_GUARD])
        .battlefield(P0, &[LLANOWAR_ELVES, PLAINS, PLAINS])
        .library(P0, LANDS)
        .battlefield(P1, &[SNAPCASTER_MAGE, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, FORTRESS_KIN_GUARD)]),
    // Warden of the Grove has three counters, so the Bears that enter endure 3: the permanent
    // that endures is not the source of the ability.
    Scenario::new("endure-another")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[GRIZZLY_BEARS])
        .permanents(
            P0,
            &[
                Permanent::new(WARDEN_OF_THE_GROVE).counters(CounterKind::PlusOne, 3),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .library(P0, LANDS)
        .battlefield(P1, &[SNAPCASTER_MAGE, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, GRIZZLY_BEARS)]),
    // Visionary Augmenter enters with fabricate 2, so both answers are plural.
    Scenario::new("fabricate-two")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[VISIONARY_AUGMENTER])
        .battlefield(P0, &[LLANOWAR_ELVES, PLAINS, PLAINS, PLAINS, PLAINS])
        .library(P0, LANDS)
        .battlefield(P1, &[SNAPCASTER_MAGE, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, VISIONARY_AUGMENTER)]),
    // Curator of Destinies has the human separate five cards into two piles.
    Scenario::new("curator-separating")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[CURATOR_OF_DESTINIES])
        .battlefield(P0, &[ISLAND; 6])
        .library(P0, CURATED)
        .battlefield(P1, &[LLANOWAR_ELVES, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, CURATOR_OF_DESTINIES)]),
    // The opponent's Curator of Destinies has two cards face down and three face up, and the human
    // chooses a pile.
    Scenario::new("curator-choosing")
        .at(4, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[LLANOWAR_ELVES, FOREST, FOREST])
        .library(P0, LANDS)
        .hand(P1, &[CURATOR_OF_DESTINIES])
        .battlefield(P1, &[ISLAND; 6])
        .library(P1, CURATED)
        .actions(&[
            Action::cast(P1, CURATOR_OF_DESTINIES),
            Action::answer(
                P1,
                DecisionKind::ChooseUpTo,
                Pick::Card {
                    card: SNAPCASTER_MAGE,
                },
            ),
            Action::answer(
                P1,
                DecisionKind::ChooseUpTo,
                Pick::Card { card: MANA_DRAIN },
            ),
            Action::answer(P1, DecisionKind::ChooseUpTo, Pick::Done),
        ]),
];
