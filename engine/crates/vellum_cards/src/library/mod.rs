//! Hand-written scenarios of the rules library's entries, in a tree that mirrors the library's modules. Rules code names no card and
//! the oracles play real ones, so an entry's scenario lives here: it uses basic lands, the
//! designated props ([`crate::props`]) and one card that has the effect.

use vellum_scenario::Scenario;

use crate::{names, props};

pub mod ability_costs;
pub mod actions;
pub mod aggregates;
pub mod attackers_count;
pub mod block_triggers;
pub mod casting;
pub mod choices;
pub mod chosen;
pub mod coins;
pub mod combat;
pub mod combat_roles;
pub mod continuous;
pub mod copies;
pub mod costs;
pub mod counters;
pub mod crew_and_day;
pub mod crimes;
pub mod damage;
pub mod delayed_triggers;
pub mod devotion;
pub mod do_once;
pub mod dungeons;
mod eldrazi_aggro;
mod elves;
pub mod emblems;
pub mod expend;
pub mod first_time;
pub mod keywords;
#[expect(
    clippy::module_inception,
    reason = "the rules library's module for a library, CR 401"
)]
pub mod library;
pub mod library_acts;
pub mod life;
pub mod linked;
pub mod mana;
pub mod mana_triggers;
pub mod modified;
pub mod multiplayer;
pub mod paid;
pub mod replacement;
pub mod retarget;
pub mod roles;
pub mod shared;
pub mod tallies;
pub mod targets_filter;
pub mod tokens;
pub mod triggers;
pub mod turn;
pub mod zones;

/// The entries' scenarios: the library module, the card that has the effect, and the
/// scenarios, which the oracles play as that card's. Keyword entries are in
/// [`keywords::SCENARIOS`], and [`by_card`] reads both lists.
pub static SCENARIOS: &[(&str, &str, &[Scenario])] = &[
    (
        "eldrazi_aggro",
        names::CHALICE_OF_THE_VOID,
        eldrazi_aggro::CHALICE_DISCOUNTS,
    ),
    (
        "eldrazi_aggro",
        names::THOUGHT_KNOT_SEER,
        eldrazi_aggro::SEER_DISMEMBER,
    ),
    (
        "eldrazi_aggro",
        names::NULL_ROD,
        eldrazi_aggro::ROD_FLUTE_CHALICE,
    ),
    (
        "eldrazi_aggro",
        names::IT_THAT_HERALDS_THE_END,
        eldrazi_aggro::HERALD_TOKENS,
    ),
    (
        "eldrazi_aggro",
        names::ELDRAZI_OBLIGATOR,
        eldrazi_aggro::OBLIGATOR_PAYMENT,
    ),
    (
        "attackers_count",
        names::BOROS_ELITE,
        attackers_count::BATTALION,
    ),
    (
        "attackers_count",
        names::ARMASAUR_GUIDE,
        attackers_count::ATTACK_WITH,
    ),
    (
        "triggers",
        names::SENTINEL_OF_THE_NAMELESS_CITY,
        triggers::ENTERS_OR_ATTACKS,
    ),
    ("library", names::UNDERCITY_SEWERS, library::SURVEIL),
    ("library", names::CURATE, library::SURVEIL_AND_DRAW),
    (
        "actions::counter",
        names::MANA_TITHE,
        actions::counter::UNLESS_PAID,
    ),
    (
        "actions::counter",
        names::NO_MORE_LIES,
        actions::counter::SCENARIOS,
    ),
    (
        "actions::counter",
        names::COUNTERSPELL,
        actions::counter::GRAVEYARD,
    ),
    (
        "actions::counter",
        names::COUNTERSPELL,
        actions::counter::SELF_TARGET,
    ),
    (
        "actions::counter",
        names::COUNTERSPELL,
        actions::counter::SAME_NAME,
    ),
    (
        "actions::blight",
        names::BOGSLITHERS_EMBRACE,
        actions::blight::SCENARIOS,
    ),
    (
        "actions::bolster",
        names::SANDSTEPPE_SCAVENGER,
        actions::bolster::SCENARIOS,
    ),
    (
        "actions::connive",
        names::LEDGER_SHREDDER,
        actions::connive::SCENARIOS,
    ),
    (
        "actions::earthbend",
        names::EARTHBENDING_LESSON,
        actions::earthbend::SCENARIOS,
    ),
    (
        "actions::explore",
        names::GET_LOST,
        actions::explore::SCENARIOS,
    ),
    (
        "actions::fateseal",
        names::JACE_THE_MIND_SCULPTOR,
        actions::fateseal::TOP_OR_BOTTOM,
    ),
    (
        "actions::fateseal",
        names::JACE_THE_MIND_SCULPTOR,
        actions::fateseal::SCENARIOS,
    ),
    (
        "actions::sacrifice",
        names::CATACLYSM,
        actions::sacrifice::KEEP_BY_TYPE,
    ),
    (
        "actions::search",
        names::TRINKET_MAGE,
        actions::search::FIND_AND_REVEAL,
    ),
    (
        "actions::search",
        names::WINDS_OF_ABANDON,
        actions::search::SCENARIOS,
    ),
    (
        "actions::search",
        names::LILIANAS_SHADE,
        actions::search::TRIGGERED_SEARCH,
    ),
    (
        "actions::shuffle",
        names::TIMETWISTER,
        actions::shuffle::SCENARIOS,
    ),
    (
        "actions::fight",
        names::PREY_UPON,
        actions::fight::SCENARIOS,
    ),
    (
        "actions::tap",
        names::TEFERI_HERO_OF_DOMINARIA,
        actions::tap::SCENARIOS,
    ),
    (
        "actions::manifest",
        names::RANSOM_NOTE,
        actions::manifest::SCENARIOS,
    ),
    (
        "actions::manifest_dread",
        names::ABHORRENT_OCULUS,
        actions::manifest_dread::SCENARIOS,
    ),
    (
        "actions::monstrosity",
        names::ARBOR_COLOSSUS,
        actions::monstrosity::SCENARIOS,
    ),
    (
        "actions::transform",
        names::JACE_VRYNS_PRODIGY,
        actions::transform::SCENARIOS,
    ),
    (
        "casting",
        names::MALCOLM_ALLURING_SCOUNDREL,
        casting::SCENARIOS,
    ),
    ("casting", names::JACE_VRYNS_PRODIGY, casting::PERMITTED),
    (
        "casting",
        crate::props::VANILLA.card,
        casting::SORCERY_TIMING,
    ),
    (
        "casting",
        names::TEFERI_TIME_RAVELER,
        casting::LOYALTY_TIMING,
    ),
    ("casting", names::GET_LOST, casting::LEGAL_TARGETS),
    ("casting", names::THIEVING_SKYDIVER, casting::KICKER_X),
    (
        "casting",
        names::THORNSCAPE_BATTLEMAGE,
        casting::DUAL_KICKER,
    ),
    ("casting", names::THUNDERTRAP_TRAINER, casting::OFFSPRING),
    (
        "casting",
        names::OVERLORD_OF_THE_MISTMOORS,
        casting::IMPENDING,
    ),
    ("casting", names::THOUGHT_MONITOR, casting::AFFINITY),
    ("casting", names::STRIP_MINE, casting::SACRIFICED_SOURCE),
    (
        "casting",
        crate::props::ARTIFACT.card,
        casting::TRIGGER_TARGETS,
    ),
    ("casting", names::TENDRILS_OF_AGONY, casting::STORM),
    ("casting", names::SOUL_TRANSFER, casting::CONDITIONAL_MODES),
    ("casting", names::THUNDER_MAGIC, casting::TIERED),
    ("casting", names::MOCKINGBIRD, casting::MANA_SPENT),
    (
        "casting",
        names::LAVINIA_AZORIUS_RENEGADE,
        casting::CAST_MANA_VALUE_LIMIT,
    ),
    ("casting", names::ONCE_UPON_A_TIME, casting::FIRST_SPELL),
    (
        "casting",
        names::SNUFF_OUT,
        casting::CONDITIONAL_ALTERNATIVE,
    ),
    ("casting", names::DONATELLOS_TECHNIQUE, casting::SNEAK),
    ("casting", names::SHATTERING_SPREE, casting::REPLICATE),
    ("casting", names::FIERCE_RETRIBUTION, casting::CLEAVE),
    ("copies", names::SYNDIC_OF_TITHES, copies::EXTORT),
    ("copies", names::POWDER_GANGER, copies::SQUAD),
    ("copies", names::GHASTLY_DISCOVERY, copies::CONSPIRE),
    ("copies", names::EXCAVATION_TECHNIQUE, copies::DEMONSTRATE),
    ("casting", names::MAMMOTH_BELLOW, casting::HARMONIZE),
    ("choices", names::ELITE_SPELLBINDER, choices::SCENARIOS),
    (
        "choices",
        names::WRATH_OF_THE_SKIES,
        choices::PAY_ANY_COUNTERS,
    ),
    ("choices", names::OVERWHELMING_SURGE, choices::MODE_RANGE),
    ("choices", names::BOND_OF_PASSION, choices::DISTINCT_TARGETS),
    ("coins", names::MANA_CRYPT, coins::SCENARIOS),
    ("coins", names::ARCANE_INVESTIGATOR, coins::ROLL_D20_TABLE),
    (
        "block_triggers",
        names::GLOOM_SOWER,
        block_triggers::BLOCKED_BY_EACH,
    ),
    (
        "block_triggers",
        names::DEEPROOT_WARRIOR,
        block_triggers::BLOCKED_ONCE,
    ),
    ("combat", props::VANILLA.card, combat::DECLARATIONS),
    ("combat_roles", names::SMITE, combat_roles::STILL_BLOCKED),
    (
        "aggregates",
        names::FUNGAL_SPROUTING,
        aggregates::GREATEST_POWER,
    ),
    (
        "aggregates",
        names::FIELD_OF_THE_DEAD,
        aggregates::DIFFERENT_NAMES,
    ),
    (
        "targets_filter",
        names::GNARLBACK_RHINO,
        targets_filter::TARGETS_THIS,
    ),
    (
        "modified",
        names::KODAMA_OF_THE_WEST_TREE,
        modified::MODIFIED,
    ),
    (
        "modified",
        names::GLASS_OF_THE_GUILDPACT,
        modified::MULTICOLORED,
    ),
    (
        "combat_roles",
        names::RIGHTEOUSNESS,
        combat_roles::BLOCKING_ONLY,
    ),
    ("combat", names::WHITE_KNIGHT, combat::FIRST_STRIKE),
    ("combat", names::FENCING_ACE, combat::DOUBLE_STRIKE),
    ("combat", names::GET_LOST, combat::REMOVED_BLOCKER),
    ("combat", names::GET_LOST, combat::REMOVED_PLANESWALKER),
    (
        "combat",
        names::INVASION_OF_ZENDIKAR,
        combat::ATTACK_AND_DEFEAT_SIEGE,
    ),
    ("combat", names::BLOODGHAST, combat::CANNOT_BLOCK),
    ("combat", names::LURE, combat::MUST_BLOCK),
    ("combat", names::ALLEY_STRANGLER, combat::MENACE),
    ("combat", names::CHARGING_RHINO, combat::BLOCKED_BY_AT_MOST),
    ("combat", names::TREETOP_RANGERS, combat::BLOCKED_BY_FILTER),
    ("combat", names::RHOX, combat::ASSIGNS_AS_THOUGH_UNBLOCKED),
    ("combat", names::OPHIDIAN, combat::ASSIGNS_NO_DAMAGE),
    ("combat", names::DAUTHI_MARAUDER, combat::SHADOW),
    (
        "combat",
        names::WALL_OF_ONE_THOUSAND_CUTS,
        combat::DEFENDER_WAIVER,
    ),
    ("combat", names::BLOODROCK_CYCLOPS, combat::MUST_ATTACK),
    ("combat", names::PROPAGANDA, combat::ATTACK_COST),
    (
        "continuous",
        names::TEFERI_TIME_RAVELER,
        continuous::SCENARIOS,
    ),
    (
        "continuous",
        names::GAEAS_HERALD,
        continuous::COUNTER_PROTECTION,
    ),
    (
        "continuous",
        names::OPALESCENCE,
        continuous::ANIMATED_ENCHANTMENTS,
    ),
    (
        "continuous",
        names::BLOOD_MOON,
        continuous::SETTING_LAND_TYPES,
    ),
    (
        "continuous",
        names::DARK_MATTER_MANIPULATOR,
        continuous::GRAVEYARD_GROUPS,
    ),
    ("continuous", names::DRYAD_ARBOR, continuous::LAND_CREATURE),
    ("continuous", names::GLORIOUS_ANTHEM, continuous::ANTHEM),
    (
        "continuous",
        names::PEOPLE_OF_THE_WOODS,
        continuous::DEFINED_TOUGHNESS,
    ),
    (
        "continuous",
        names::ARCHETYPE_OF_COURAGE,
        continuous::KEYWORD_LOSS,
    ),
    (
        "continuous",
        names::CURSED_TOTEM,
        continuous::ACTIVATION_LOCK,
    ),
    ("continuous", names::DEATH_WIND, continuous::SIGNED_PT),
    (
        "continuous",
        names::VIGILANCE,
        continuous::ABILITIES_IN_TIMESTAMP_ORDER,
    ),
    (
        "continuous",
        names::SOWER_OF_TEMPTATION,
        continuous::WHILE_SOURCE_REMAINS,
    ),
    (
        "continuous",
        names::MURK_DWELLERS,
        continuous::UNTIL_END_OF_COMBAT,
    ),
    (
        "continuous",
        names::SHAPESHARER,
        continuous::COPY_UNTIL_YOUR_NEXT_TURN,
    ),
    ("costs", names::THIRST_FOR_DISCOVERY, costs::SCENARIOS),
    (
        "ability_costs",
        names::POWER_ARTIFACT,
        ability_costs::SCENARIOS,
    ),
    ("paid", names::MIREN_THE_MOANING_WELL, paid::SCENARIOS),
    ("paid", names::ARROGANT_POET, paid::ARROGANT_POET),
    (
        "costs",
        names::THRILL_OF_POSSIBILITY,
        costs::DISCARD_TO_CAST,
    ),
    ("costs", names::VILLAGE_RITES, costs::SACRIFICE_TO_CAST),
    (
        "ability_costs",
        names::SPARAS_HEADQUARTERS,
        ability_costs::CYCLING,
    ),
    (
        "ability_costs",
        names::SILKBIND_FAERIE,
        ability_costs::UNTAP,
    ),
    ("ability_costs", names::MILLIKIN, ability_costs::MILL),
    ("costs", names::TITHING_BLADE, costs::CRAFT),
    (
        "costs",
        names::OTAWARA_SOARING_CITY,
        costs::CHANNEL_REDUCTION,
    ),
    ("costs", names::QUIRION_RANGER, costs::ONCE_EACH_TURN),
    ("costs", names::CHORD_OF_CALLING, costs::CONVOKE),
    (
        "costs",
        names::IT_THAT_HERALDS_THE_END,
        costs::X_MANA_VALUE_DISCOUNT,
    ),
    ("costs", names::VENERATED_LOXODON, costs::CONVOKED),
    (
        "costs",
        names::HOGAAK_ARISEN_NECROPOLIS,
        costs::DELVE_AND_CONVOKE,
    ),
    ("costs", names::CRYSTAL_ROD, costs::MAY_PAY),
    ("costs", names::DISRUPTOR_FLUTE, costs::NAMED_SPELL_COSTS),
    ("costs", names::DAMPING_SPHERE, costs::SPELL_TAX),
    ("costs", names::DEAFENING_SILENCE, costs::SPELL_CAP),
    ("costs", names::VICIOUS_OFFERING, costs::KICKER_SACRIFICE),
    ("costs", names::BLACKBLADE_REFORGED, costs::EQUIP_QUALITY),
    ("costs", names::MEMORIAL_VAULT, costs::TOP_X),
    ("costs", names::CONSIGN_TO_DUST, costs::STRIVE),
    ("costs", names::SAMPLE_COLLECTOR, costs::EVIDENCE),
    ("dungeons", names::ACERERAK_THE_ARCHLICH, dungeons::VENTURE),
    (
        "dungeons",
        names::CAVES_OF_CHAOS_ADVENTURER,
        dungeons::CAVES,
    ),
    (
        "dungeons",
        names::DUNGEON_OF_THE_MAD_MAGE,
        dungeons::MAD_MAGE,
    ),
    ("dungeons", names::LOST_MINE_OF_PHANDELVER, dungeons::MINE),
    ("dungeons", names::TOMB_OF_ANNIHILATION, dungeons::TOMB),
    ("counters", names::SHARKTOCRAB, counters::COUNTERS_PUT),
    ("counters", names::GHOR_CLAN_WRECKER, counters::RIOT),
    ("counters", names::DEAD_REVELER, counters::UNLEASH),
    ("counters", names::AQUASTRAND_SPIDER, counters::GRAFT),
    ("counters", names::AVEN_WARHAWK, counters::AMPLIFY),
    ("counters", names::THUNDER_BRUTE, counters::TRIBUTE),
    ("counters", names::LOCH_MARE, counters::ANY_COUNTER_COSTS),
    ("counters", names::ELVEN_RITE, counters::DISTRIBUTED),
    ("damage", names::MANA_CRYPT, damage::SCENARIOS),
    ("damage", names::LIGHTNING_BOLT, damage::ANY_TARGET),
    ("damage", names::MAZE_OF_ITH, damage::COMBAT_PREVENTION),
    ("damage", names::FIRE_ICE, damage::DIVIDED),
    ("damage", names::BOROS_RECKONER, damage::DEALT_DAMAGE),
    ("damage", names::SWOOPING_PROTECTOR, damage::SHIELD_COUNTER),
    ("damage", names::SWOOPING_PROTECTOR, damage::SHIELD_RULINGS),
    ("chosen", names::STUFFY_DOLL, chosen::CHOSEN_PLAYER),
    (
        "chosen",
        names::GRUMGULLY_THE_GENEROUS,
        chosen::OTHERS_ENTER_WITH_COUNTERS,
    ),
    (
        "chosen",
        names::FERTILE_IMAGINATION,
        chosen::CHOSEN_CARD_TYPE,
    ),
    (
        "chosen",
        names::ADAPTIVE_AUTOMATON,
        chosen::CHOSEN_CREATURE_TYPE,
    ),
    (
        "chosen",
        names::CONVINCING_MIRAGE,
        chosen::CHOSEN_BASIC_LAND_TYPE,
    ),
    ("chosen", names::HERALDIC_BANNER, chosen::CHOSEN_COLOR_MANA),
    ("crimes", names::BLOOD_HUSTLER, crimes::CRIMES),
    ("damage", names::HYPNOTIC_SPECTER, damage::DAMAGE_TO_PLAYER),
    (
        "damage",
        names::KASHI_TRIBE_WARRIORS,
        damage::DEALS_DAMAGE_TO_A_CREATURE,
    ),
    (
        "damage",
        names::WARREN_SCOURGE_ELF,
        damage::SUBTYPE_PROTECTION,
    ),
    (
        "replacement",
        names::DARKSTEEL_COLOSSUS,
        replacement::SELF_SHUFFLE,
    ),
    ("life", names::PLATINUM_ANGEL, life::GAME_LOCKS),
    ("life", names::RAMPAGING_FEROCIDON, life::CANT_GAIN_LIFE),
    ("life", names::AJANIS_PRIDEMATE, life::GAINS_LIFE),
    ("life", names::LIGHT_OF_PROMISE, life::GRANTED_GAINS_LIFE),
    ("life", names::EXQUISITE_BLOOD, life::LOSES_LIFE),
    ("first_time", first_time::MENTOR, first_time::VALIANT),
    ("first_time", first_time::HEALER, first_time::LIFE),
    ("do_once", do_once::GREMLIN, do_once::LOOT),
    ("library_acts", library_acts::SPYBUG, library_acts::SURVEIL),
    (
        "library_acts",
        library_acts::ARCHIVIST,
        library_acts::SEARCH,
    ),
    ("expend", expend::BRUISER, expend::SCENARIOS),
    ("crew_and_day", crew_and_day::FANATIC, crew_and_day::CREW),
    ("crew_and_day", crew_and_day::SAGE, crew_and_day::DAY),
    (
        "devotion",
        names::PURPHOROS_GOD_OF_THE_FORGE,
        devotion::BELOW_DEVOTION,
    ),
    (
        "delayed_triggers",
        names::TEFERI_HERO_OF_DOMINARIA,
        delayed_triggers::SCENARIOS,
    ),
    (
        "delayed_triggers",
        names::MANA_DRAIN,
        delayed_triggers::NEXT_MAIN_PHASE,
    ),
    (
        "delayed_triggers",
        names::FLICKERWISP,
        delayed_triggers::RETURN_TO_OWNER,
    ),
    (
        "emblems",
        names::TEFERI_HERO_OF_DOMINARIA,
        emblems::SCENARIOS,
    ),
    ("emblems", names::ENRAGED_HUORN, emblems::RING_TEMPTS_TWICE),
    ("library", names::OUST, library::SECOND_FROM_TOP),
    (
        "library",
        names::JACE_THE_MIND_SCULPTOR,
        library::PUT_BACK_IN_ORDER,
    ),
    ("library", names::STOCK_UP, library::DIG),
    (
        "library",
        names::COUNTRYSIDE_CRUSHER,
        library::REVEAL_LANDS_AND_REPEAT,
    ),
    ("library", names::JACE_THE_MIND_SCULPTOR, library::PUT_BACK),
    ("library", names::SUBTLETY, library::TOP_OR_BOTTOM),
    ("library", names::AUGUR_OF_AUTUMN, library::LIBRARY_TOP),
    ("library", names::COURSER_OF_KRUPHIX, library::REVEALED_TOP),
    ("retarget", retarget::MISDIRECTION, retarget::SCENARIOS),
    ("linked", names::CURRENCY_CONVERTER, linked::SCENARIOS),
    ("mana", names::MANA_DRAIN, mana::SCENARIOS),
    ("mana", names::DEATHRITE_SHAMAN, mana::ONE_COLOR_MANA),
    ("mana", names::MANA_CRYPT, mana::FLOATING_MANA),
    ("mana", crate::props::VANILLA.card, mana::EQUIVALENT_SOURCES),
    ("mana", names::AZORIUS_SIGNET, mana::PRICED_MANA),
    ("mana", names::KRARK_CLAN_IRONWORKS, mana::OUTLET_MANA),
    ("mana", names::HIGH_TIDE, mana::HIGH_TIDE),
    ("mana", names::MANA_FLARE, mana::MANA_FLARE),
    ("mana", names::WILD_GROWTH, mana::WILD_GROWTH),
    ("mana", names::DAMPING_SPHERE, mana::LAND_MANA_REPLACEMENT),
    ("mana", names::MANA_REFLECTION, mana::MANA_REFLECTION),
    ("mana", names::REFLECTING_POOL, mana::REFLECTING_POOL),
    ("mana", names::GEMHIDE_SLIVER, mana::GRANTED_MANA),
    (
        "replacement",
        names::GRAFDIGGERS_CAGE,
        replacement::PROHIBITED_ENTRY,
    ),
    (
        "replacement",
        names::CLEVER_IMPERSONATOR,
        replacement::COPIES_TRANSFORMED_PERMANENT,
    ),
    (
        "replacement",
        names::DARK_DEPTHS,
        replacement::ENTERS_WITH_COUNTERS,
    ),
    (
        "replacement",
        names::DOUBLING_SEASON,
        replacement::DOUBLED_COUNTERS,
    ),
    (
        "replacement",
        names::HARDENED_SCALES,
        replacement::PLUS_ONE_COUNTER,
    ),
    (
        "replacement",
        names::FIERY_EMANCIPATION,
        replacement::TRIPLED_DAMAGE,
    ),
    (
        "tokens",
        names::ADELINE_RESPLENDENT_CATHAR,
        tokens::ATTACKING,
    ),
    ("roles", names::MONSTROUS_RAGE, roles::SCENARIOS),
    ("roles", names::MONSTROUS_RAGE, roles::DOUBLED),
    ("tallies", names::ENTERPRISING_SCALLYWAG, tallies::DESCENDED),
    ("tokens", names::DALKOVAN_PACKBEASTS, tokens::MOBILIZE),
    ("tokens", names::FLAMERUSH_RIDER, tokens::ARRIVING_COPIES),
    ("tokens", names::FRACTURED_IDENTITY, tokens::COPIES),
    ("tokens", names::PARALLEL_LIVES, tokens::DOUBLED),
    ("triggers", names::THIEVING_SKYDIVER, triggers::X_FROM_SPELL),
    (
        "triggers",
        names::OVERLORD_OF_THE_MISTMOORS,
        triggers::CONTROLLERS_END_STEP,
    ),
    ("triggers", names::DRESS_DOWN, triggers::OPPONENTS_STEP),
    ("triggers", names::COPPER_TABLET, triggers::EACH_UPKEEP),
    ("triggers", names::FALLOWSAGE, triggers::BECOMES_TAPPED),
    ("triggers", names::SHARK_TYPHOON, triggers::CYCLED),
    ("triggers", names::FLESHTAKER, triggers::SACRIFICES),
    ("triggers", names::HARMONIC_SLIVER, triggers::GRANTED_ENTERS),
    (
        "triggers",
        names::SIDISI_BROOD_TYRANT,
        triggers::ONE_OR_MORE_MILLED,
    ),
    (
        "triggers",
        names::AGATHAS_SOUL_CAULDRON,
        triggers::REFLEXIVE,
    ),
    (
        "triggers",
        names::SEASONED_CRYOMANCER,
        triggers::REFLEXIVE_COUNT,
    ),
    (
        "triggers",
        names::WALKING_SARCOPHAGUS,
        triggers::SPEED_RISES_ONCE_A_TURN,
    ),
    ("turn", names::MINDSLAVER, turn::CONTROLLED_TURN),
    ("turn", names::ISLAND, turn::FIRST_DRAW),
    ("turn", names::ISLAND, turn::LAND_PLAY),
    ("turn", names::PLAINS, turn::CLEANUP),
    ("turn", names::FROST_BREATH, turn::SKIPPED_UNTAP),
    ("turn", names::OUTLAND_LIBERATOR, turn::DAY_BECOMES_NIGHT),
    ("turn", names::DEFIANT_STAND, turn::ATTACKED_THIS_STEP),
    ("turn", names::AUGUR_IL_VEC, turn::UPKEEP_ACTIVATION),
    ("turn", names::RUBINIA_SOULSINGER, turn::KEEP_TAPPED),
    (
        "zones",
        names::CURRENCY_CONVERTER,
        zones::PUT_INTO_GRAVEYARD,
    ),
    ("zones", names::SPARAS_HEADQUARTERS, zones::HAND_ACTIVATION),
    ("zones", names::BLOODGHAST, zones::RETURN_FROM_GRAVEYARD),
    ("zones", names::BLOODGHAST, zones::GRAVEYARD_RETURN),
    ("zones", names::ELITE_SPELLBINDER, zones::LOOK_AT),
    ("zones", names::BLOATED_CONTAMINATOR, zones::PROLIFERATE),
    (
        "zones",
        names::SINK_INTO_STUPOR,
        zones::DECLINE_LIFE_TO_ENTER_UNTAPPED,
    ),
    (
        "zones",
        names::SINK_INTO_STUPOR,
        zones::PAY_LIFE_TO_ENTER_UNTAPPED,
    ),
    ("zones", names::SPARAS_HEADQUARTERS, zones::ENTERS_TAPPED),
    ("zones", names::SILKWEAVER_ELITE, zones::REVOLT),
    ("zones", names::HERMIT_DRUID, zones::REVEAL_UNTIL_THEN),
    (
        "zones",
        names::CRUCIBLE_OF_WORLDS,
        zones::PLAY_LAND_FROM_GRAVEYARD,
    ),
    (
        "elves",
        names::GRIST_THE_HUNGER_TIDE,
        elves::ZENITH_FINDS_GRIST,
    ),
    ("elves", names::BADGERMOLE_CUB, elves::CUB_FETCH_LOOP),
    ("elves", names::GAEAS_CRADLE, elves::CRADLE_BURST),
    ("elves", names::WIREWOOD_SYMBIOTE, elves::SYMBIOTE_UNTAPS),
    (
        "elves",
        names::ALLOSAURUS_SHEPHERD,
        elves::SHEPHERD_PROTECTS,
    ),
    ("elves", names::VIBRANCE, elves::VIBRANCE_MODES),
    (
        "elves",
        names::COLLECTOR_OUPHE,
        elves::OUPHE_SHUTS_ARTIFACT_MANA,
    ),
    ("elves", names::TEMUR_SABERTOOTH, elves::SABERTOOTH_BOUNCES),
    ("shared", names::ISLAND, shared::DRAW),
    ("shared", names::MENTAL_NOTE, shared::MILL),
    ("shared", names::OUST, shared::RETURN_TO_TOP),
    ("shared", names::TIMETWISTER, shared::SHUFFLE),
    ("shared", names::TIMETWISTER, shared::SIMULTANEOUS_DRAW),
    ("shared", names::ISLAND, shared::FREE_MULLIGAN),
    ("shared", names::ISLAND, shared::DECKING),
    ("shared", names::SNAPCASTER_MAGE, shared::FLASHBACK),
    ("shared", names::ISLAND, shared::ISLAND),
    ("multiplayer", names::CONTROL_MAGIC, multiplayer::LEAVE),
    (
        "multiplayer",
        names::GRIZZLY_BEARS,
        multiplayer::ATTACK_TWO_PLAYERS,
    ),
    (
        "multiplayer",
        names::COMMAND_TOWER,
        multiplayer::COMMANDER_TAX,
    ),
    (
        "multiplayer",
        names::ARCANE_SIGNET,
        multiplayer::BOUNCED_COMMANDER,
    ),
    (
        "multiplayer",
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
        multiplayer::DEAD_COMMANDER,
    ),
    (
        "multiplayer",
        names::GRISELBRAND,
        multiplayer::COMMANDER_DAMAGE,
    ),
    (
        "mana_triggers",
        names::FERTILE_GROUND,
        mana_triggers::ANY_COLOR,
    ),
    (
        "mana_triggers",
        names::BURNING_EARTH,
        mana_triggers::TAPPED_FOR_MANA,
    ),
];

/// The scenarios by the card that has the effect, as a card's own are listed
/// ([`crate::SCENARIOS`]).
pub fn by_card() -> impl Iterator<Item = (&'static str, &'static [Scenario])> {
    SCENARIOS
        .iter()
        .chain(keywords::SCENARIOS)
        .map(|&(_, card, scenarios)| (card, scenarios))
}
