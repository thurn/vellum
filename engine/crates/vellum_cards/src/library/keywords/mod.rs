//! Keyword abilities ([CR 702](https://yawgatog.com/resources/magic-rules/#R702)).

use vellum_scenario::Scenario;

pub mod absorb;
pub mod activation_choices;
pub mod ascend;
pub mod banding;
pub mod beam_me_up;
pub mod boast;
pub mod cast_from_zone;
pub mod combat_choices;
pub mod combat_triggers;
pub mod compleated;
pub mod converted_returns;
pub mod converting;
pub mod converting_outcomes;
pub mod counter_triggers;
pub mod damage_counters;
pub mod deathtouch;
pub mod decayed;
pub mod defender;
pub mod devoid;
pub mod encore;
pub mod evasion;
pub mod evolve;
pub mod exalted;
pub mod exert;
pub mod extra_costs;
pub mod fabricate;
pub mod firebending;
pub mod flanking;
pub mod flashback;
pub mod freerunning;
pub mod frenzy;
pub mod gift;
pub mod given_blitz;
pub mod given_casualty;
pub mod given_evoke;
pub mod given_madness;
pub mod given_miracle;
pub mod given_modular;
pub mod given_offspring;
pub mod given_prowl;
pub mod given_sticker_kicker;
pub mod hexproof;
pub mod hideaway;
pub mod increment;
pub mod indestructible;
pub mod landwalk;
pub mod lifelink;
pub mod madness;
pub mod mayhem;
pub mod morph;
pub mod myriad;
pub mod permanent_costs;
pub mod provoke;
pub mod rampage;
pub mod read_ahead;
pub mod reconfigure;
pub mod ripple;
pub mod shroud;
pub mod soulbond;
pub mod split_second;
pub mod storied;
pub mod token_choices;
pub mod trample;
pub mod undying;
pub mod vanishing;
pub mod ward;
pub mod warp;
pub mod web_slinging;

/// The keyword modules' scenarios by card, which [`super::by_card`] reads. Each module
/// lists its own in its `BY_CARD`.
pub(super) static MODULES: &[&[(&str, &[Scenario])]] = &[
    absorb::BY_CARD,
    activation_choices::BY_CARD,
    ascend::BY_CARD,
    banding::BY_CARD,
    beam_me_up::BY_CARD,
    boast::BY_CARD,
    cast_from_zone::BY_CARD,
    combat_choices::BY_CARD,
    combat_triggers::BY_CARD,
    compleated::BY_CARD,
    converted_returns::BY_CARD,
    converting::BY_CARD,
    converting_outcomes::BY_CARD,
    counter_triggers::BY_CARD,
    damage_counters::BY_CARD,
    deathtouch::BY_CARD,
    decayed::BY_CARD,
    defender::BY_CARD,
    devoid::BY_CARD,
    encore::BY_CARD,
    evasion::BY_CARD,
    evolve::BY_CARD,
    exalted::BY_CARD,
    exert::BY_CARD,
    extra_costs::BY_CARD,
    fabricate::BY_CARD,
    firebending::BY_CARD,
    flanking::BY_CARD,
    flashback::BY_CARD,
    freerunning::BY_CARD,
    frenzy::BY_CARD,
    gift::BY_CARD,
    given_casualty::BY_CARD,
    given_blitz::BY_CARD,
    given_evoke::BY_CARD,
    given_madness::BY_CARD,
    given_miracle::BY_CARD,
    given_modular::BY_CARD,
    given_offspring::BY_CARD,
    given_prowl::BY_CARD,
    given_sticker_kicker::BY_CARD,
    hexproof::BY_CARD,
    hideaway::BY_CARD,
    increment::BY_CARD,
    indestructible::BY_CARD,
    landwalk::BY_CARD,
    lifelink::BY_CARD,
    madness::BY_CARD,
    mayhem::BY_CARD,
    morph::BY_CARD,
    myriad::BY_CARD,
    permanent_costs::BY_CARD,
    provoke::BY_CARD,
    rampage::BY_CARD,
    read_ahead::BY_CARD,
    reconfigure::BY_CARD,
    ripple::BY_CARD,
    shroud::BY_CARD,
    soulbond::BY_CARD,
    split_second::BY_CARD,
    storied::BY_CARD,
    token_choices::BY_CARD,
    trample::BY_CARD,
    undying::BY_CARD,
    vanishing::BY_CARD,
    ward::BY_CARD,
    warp::BY_CARD,
    web_slinging::BY_CARD,
];
