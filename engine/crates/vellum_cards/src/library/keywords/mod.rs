//! Keyword abilities ([CR 702](https://yawgatog.com/resources/magic-rules/#R702)).

use vellum_scenario::Scenario;

use crate::names;

pub mod activation_choices;
pub mod ascend;
pub mod banding;
pub mod boast;
pub mod cast_from_zone;
pub mod combat_choices;
pub mod combat_triggers;
pub mod counter_triggers;
pub mod damage_counters;
pub mod deathtouch;
pub mod decayed;
pub mod defender;
pub mod devoid;
pub mod encore;
pub mod enlist;
pub mod evasion;
pub mod evolve;
pub mod exalted;
pub mod exert;
pub mod extra_costs;
pub mod fabricate;
pub mod firebending;
pub mod flanking;
pub mod flashback;
pub mod gift;
pub mod hexproof;
pub mod hideaway;
pub mod indestructible;
pub mod landwalk;
pub mod lifelink;
pub mod permanent_costs;
pub mod provoke;
pub mod rampage;
pub mod reconfigure;
pub mod shroud;
pub mod soulbond;
pub mod split_second;
pub mod token_choices;
pub mod trample;
pub mod undying;
pub mod vanishing;
pub mod ward;

/// The keyword entries of the library's scenarios ([`super::SCENARIOS`]), listed here so that
/// list stays short: the library module, the card that has the effect, and the scenarios.
pub static SCENARIOS: &[(&str, &str, &[Scenario])] = &[
    (
        "keywords::activation_choices",
        names::NETTLECYST,
        activation_choices::LIVING_WEAPON,
    ),
    (
        "keywords::activation_choices",
        names::CAUSTIC_BRONCO,
        activation_choices::SADDLE,
    ),
    (
        "keywords::activation_choices",
        names::WARMAKER_GUNSHIP,
        activation_choices::STATION,
    ),
    (
        "keywords::activation_choices",
        names::GUARDIAN_SCALELORD,
        activation_choices::BACKUP,
    ),
    (
        "keywords::activation_choices",
        names::LOOT_THE_PATHFINDER,
        activation_choices::EXHAUST,
    ),
    (
        "keywords::activation_choices",
        names::VOLCANIC_VILLAIN,
        activation_choices::POWER_UP,
    ),
    (
        "keywords::activation_choices",
        names::WHISPERWOOD_ELEMENTAL,
        activation_choices::MANIFEST,
    ),
    (
        "keywords::activation_choices",
        names::STRATUS_DANCER,
        activation_choices::MEGAMORPH,
    ),
    (
        "keywords::activation_choices",
        names::UNYIELDING_GATEKEEPER,
        activation_choices::DISGUISE,
    ),
    (
        "keywords::banding",
        names::BENALISH_HERO,
        banding::HERO_SCENARIOS,
    ),
    (
        "keywords::banding",
        names::BENALISH_INFANTRY,
        banding::INFANTRY_SCENARIOS,
    ),
    (
        "keywords::deathtouch",
        names::TYPHOID_RATS,
        deathtouch::SCENARIOS,
    ),
    ("keywords::decayed", decayed::JADAR, decayed::SCENARIOS),
    ("keywords::defender", defender::PLANT, defender::SCENARIOS),
    ("keywords::encore", names::TROVE_TRACKER, encore::SCENARIOS),
    ("keywords::enlist", enlist::SKYKNIGHT, enlist::SCENARIOS),
    ("keywords::gift", names::SCRAPSHOOTER, gift::SCENARIOS),
    ("keywords::devoid", devoid::VESTIGE, devoid::SCENARIOS),
    (
        "keywords::damage_counters",
        damage_counters::ELF,
        damage_counters::INFECT_SCENARIOS,
    ),
    (
        "keywords::damage_counters",
        damage_counters::RAM_GANG,
        damage_counters::WITHER_SCENARIOS,
    ),
    ("keywords::evasion", evasion::FLYER, evasion::SCENARIOS),
    ("keywords::evasion", evasion::FEAR, evasion::FEAR_SCENARIOS),
    (
        "keywords::evasion",
        evasion::INTIMIDATE,
        evasion::INTIMIDATE_SCENARIOS,
    ),
    (
        "keywords::evasion",
        evasion::SKULK,
        evasion::SKULK_SCENARIOS,
    ),
    (
        "keywords::evasion",
        evasion::HORSEMANSHIP,
        evasion::HORSEMANSHIP_SCENARIOS,
    ),
    ("keywords::exalted", exalted::HIERARCH, exalted::SCENARIOS),
    (
        "keywords::firebending",
        firebending::SAGES,
        firebending::SCENARIOS,
    ),
    ("keywords::flanking", flanking::CAVALRY, flanking::SCENARIOS),
    ("keywords::provoke", provoke::GRAPPLER, provoke::SCENARIOS),
    ("keywords::rampage", rampage::GIANT, rampage::SCENARIOS),
    (
        "keywords::split_second",
        names::KROSAN_GRIP,
        split_second::SCENARIOS,
    ),
    ("keywords::exert", names::GLORYBRINGER, exert::SCENARIOS),
    (
        "keywords::extra_costs",
        names::THROUGH_THE_BREACH,
        extra_costs::SPLICE,
    ),
    (
        "keywords::extra_costs",
        names::THREE_STEPS_AHEAD,
        extra_costs::SPREE,
    ),
    (
        "keywords::extra_costs",
        names::BESEECH_THE_MIRROR,
        extra_costs::BARGAIN,
    ),
    (
        "keywords::extra_costs",
        names::CRABOMINATION,
        extra_costs::EMERGE,
    ),
    (
        "keywords::extra_costs",
        names::CAPSIZE,
        extra_costs::BUYBACK,
    ),
    (
        "keywords::extra_costs",
        names::TOOTH_AND_NAIL,
        extra_costs::ENTWINE,
    ),
    (
        "keywords::extra_costs",
        names::EVERFLOWING_CHALICE,
        extra_costs::MULTIKICKER,
    ),
    (
        "keywords::extra_costs",
        names::A_LITTLE_CHAT,
        extra_costs::CASUALTY,
    ),
    (
        "keywords::hideaway",
        hideaway::SHELLDOCK,
        hideaway::SCENARIOS,
    ),
    (
        "keywords::flashback",
        names::SNAPCASTER_MAGE,
        flashback::INSTANT_RESPONSE,
    ),
    (
        "keywords::flashback",
        names::SNAPCASTER_MAGE,
        flashback::SCENARIOS,
    ),
    ("keywords::hexproof", hexproof::KNIGHT, hexproof::SCENARIOS),
    ("keywords::ward", ward::KAPPA, ward::SCENARIOS),
    (
        "keywords::indestructible",
        indestructible::INDESTRUCTIBLE,
        indestructible::SCENARIOS,
    ),
    (
        "keywords::landwalk",
        landwalk::LANDWALKER,
        landwalk::SCENARIOS,
    ),
    (
        "keywords::lifelink",
        lifelink::LIFELINKER,
        lifelink::SCENARIOS,
    ),
    (
        "keywords::ascend",
        names::SECRETS_OF_THE_GOLDEN_CITY,
        ascend::SCENARIOS,
    ),
    ("keywords::boast", names::DUSKWIELDER, boast::SCENARIOS),
    (
        "keywords::reconfigure",
        reconfigure::SASH,
        reconfigure::SCENARIOS,
    ),
    ("keywords::undying", undying::MESSENGER, undying::SCENARIOS),
    (
        "keywords::ascend",
        names::SNUBHORN_SENTRY,
        ascend::PERMANENT_SCENARIOS,
    ),
    ("keywords::shroud", names::HUMBLE_BUDOKA, shroud::SCENARIOS),
    ("keywords::trample", trample::TRAMPLER, trample::SCENARIOS),
    (
        "keywords::fabricate",
        fabricate::APPRENTICE,
        fabricate::SCENARIOS,
    ),
    ("keywords::evolve", evolve::EXPERIMENT, evolve::SCENARIOS),
    (
        "keywords::soulbond",
        soulbond::SILVERHEART,
        soulbond::SCENARIOS,
    ),
    (
        "keywords::vanishing",
        vanishing::MARAUDERS,
        vanishing::SCENARIOS,
    ),
    (
        "keywords::flashback",
        names::SNAPCASTER_MAGE,
        flashback::RETURN_TO_HAND,
    ),
    (
        "keywords::combat_triggers",
        combat_triggers::DRONE,
        combat_triggers::INGEST_SCENARIOS,
    ),
    (
        "keywords::combat_triggers",
        combat_triggers::CUTTHROAT,
        combat_triggers::DETHRONE_SCENARIOS,
    ),
    (
        "keywords::combat_triggers",
        combat_triggers::PROTESTER,
        combat_triggers::MELEE_SCENARIOS,
    ),
    (
        "keywords::combat_choices",
        names::SAMURAI_OF_THE_PALE_CURTAIN,
        combat_choices::BUSHIDO_SCENARIOS,
    ),
    (
        "keywords::combat_choices",
        names::HERO_OF_BLADEHOLD,
        combat_choices::BATTLE_CRY_SCENARIOS,
    ),
    (
        "keywords::combat_choices",
        names::KRAUL_HARPOONER,
        combat_choices::UNDERGROWTH_FIGHT_SCENARIOS,
    ),
    (
        "keywords::combat_choices",
        names::PAIN_SEER,
        combat_choices::UNTAP_TRIGGER_SCENARIOS,
    ),
    (
        "keywords::combat_choices",
        names::WITHERBLOOM_APPRENTICE,
        combat_choices::MAGECRAFT_SCENARIOS,
    ),
    (
        "keywords::combat_choices",
        names::HEXING_SQUELCHER,
        combat_choices::WARD_GRANT_SCENARIOS,
    ),
    (
        "keywords::cast_from_zone",
        names::LIVING_END,
        cast_from_zone::SUSPEND_SCENARIOS,
    ),
    (
        "keywords::cast_from_zone",
        names::FIERY_TEMPER,
        cast_from_zone::MADNESS_SCENARIOS,
    ),
    (
        "keywords::cast_from_zone",
        names::SLICKSHOT_SHOW_OFF,
        cast_from_zone::PLOT_SCENARIOS,
    ),
    (
        "keywords::cast_from_zone",
        names::KAYAS_ONSLAUGHT,
        cast_from_zone::FORETELL_SCENARIOS,
    ),
    (
        "keywords::cast_from_zone",
        names::EPHEMERATE,
        cast_from_zone::REBOUND_SCENARIOS,
    ),
    (
        "keywords::cast_from_zone",
        names::SIX,
        cast_from_zone::RETRACE_SCENARIOS,
    ),
    (
        "keywords::cast_from_zone",
        names::CUT_RIBBONS,
        cast_from_zone::AFTERMATH_SCENARIOS,
    ),
    (
        "keywords::cast_from_zone",
        names::LUNARCH_VETERAN,
        cast_from_zone::DISTURB_SCENARIOS,
    ),
    (
        "keywords::permanent_costs",
        names::SCRAPWORK_MUTT,
        permanent_costs::UNEARTH_SCENARIOS,
    ),
    (
        "keywords::permanent_costs",
        names::TIMELESS_WITNESS,
        permanent_costs::ETERNALIZE_SCENARIOS,
    ),
    (
        "keywords::permanent_costs",
        names::KARMIC_GUIDE,
        permanent_costs::ECHO_SCENARIOS,
    ),
    (
        "keywords::permanent_costs",
        names::TENACIOUS_UNDERDOG,
        permanent_costs::BLITZ_SCENARIOS,
    ),
    (
        "keywords::permanent_costs",
        names::SPRINGHEART_NANTUKO,
        permanent_costs::BESTOW_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::PARALLAX_WAVE,
        counter_triggers::FADING_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::PENTAD_PRISM,
        counter_triggers::SUNBURST_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::ARCBOUND_RAVAGER,
        counter_triggers::MODULAR_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::WOODFALL_PRIMUS,
        counter_triggers::PERSIST_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::MYCOLOTH,
        counter_triggers::DEVOUR_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::SIDISI_UNDEAD_VIZIER,
        counter_triggers::EXPLOIT_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::STORMBLOOD_BERSERKER,
        counter_triggers::BLOODTHIRST_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::LEGION_WARBOSS,
        counter_triggers::MENTOR_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::TOPAN_FREEBLADE,
        counter_triggers::RENOWN_SCENARIOS,
    ),
    (
        "keywords::counter_triggers",
        names::VENERABLE_KUMO,
        counter_triggers::SOULSHIFT_SCENARIOS,
    ),
    (
        "keywords::token_choices",
        names::SUNFALL,
        token_choices::INCUBATE_SCENARIOS,
    ),
    (
        "keywords::token_choices",
        names::GENEROUS_ENT,
        token_choices::LANDCYCLING_SCENARIOS,
    ),
    (
        "keywords::token_choices",
        names::GUT_TRUE_SOUL_ZEALOT,
        token_choices::COMMANDER_INERT_SCENARIOS,
    ),
    (
        "keywords::token_choices",
        names::KABIRA_OUTRIDER,
        token_choices::PARTY_SCENARIOS,
    ),
    (
        "keywords::token_choices",
        names::VITU_GHAZI_GUILDMAGE,
        token_choices::POPULATE_SCENARIOS,
    ),
    (
        "keywords::token_choices",
        names::WHIRLPOOL_WHELM,
        token_choices::CLASH_SCENARIOS,
    ),
    (
        "keywords::token_choices",
        names::SPARRING_REGIMEN,
        token_choices::LEARN_SCENARIOS,
    ),
];
