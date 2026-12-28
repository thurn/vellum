//! Hand-written scenarios of the rules library's entries, in a tree that mirrors the library's modules. Rules code names no card and
//! the oracles play real ones, so an entry's scenario lives here: it uses basic lands, the
//! designated props ([`crate::props`]) and one card that has the effect.

use vellum_scenario::Scenario;

mod abilities_asked_for;
pub mod ability_costs;
mod ability_shield;
pub mod actions;
pub mod adventures;
pub mod again;
pub mod aggregates;
pub mod amount_costs;
pub mod amount_into_hand;
pub mod amounts;
pub mod announced_costs;
mod ante;
mod attach_and_instruct;
mod attached_auras;
pub mod attached_bans;
mod attached_combat_rules;
mod attack_history;
mod attack_parts_and_all_blockers;
mod attack_permissions;
mod attacked_players;
pub mod attackers_count;
pub mod attacking;
mod awaken;
mod bans_and_partial_prevention;
pub mod barred_attacks;
mod barred_counters;
mod barred_hands;
pub mod base_power;
mod battlefield_or_hand;
mod battlefront;
mod become_treasures;
pub mod becoming_attached;
mod beheld_and_exiled;
pub mod behold_and_anchors;
pub mod bending;
pub mod blighted_lands;
pub mod block_triggers;
mod blocking_permissions;
mod borrowed_loyalty;
mod bottomed_and_prey;
mod cant_be_attacked;
pub mod caps_and_thresholds;
mod carried_deaths_and_attacks;
pub mod cases_and_combats;
mod cast_from_anywhere;
pub mod cast_memory;
pub mod casting;
mod casting_permits;
pub mod causes_and_batches;
mod chaos_and_replicas;
pub mod checks_and_targeting;
pub mod choices;
pub mod chosen;
mod chosen_blocks;
mod chosen_counters_and_x_sacrifices;
pub mod chosen_on_return;
mod cipher;
mod clashes_and_granters;
pub mod cloaks_and_exiles;
mod clues_and_found;
pub mod coins;
mod color_refusals;
pub mod combat;
pub mod combat_and_exile;
pub mod combat_costs;
pub mod combat_damage_dealt;
pub mod combat_history;
pub mod combat_roles;
mod commander_casts;
mod commander_modes;
mod companions;
mod completed_dungeons;
mod constrained_choices;
pub mod continuous;
pub mod control_changes;
mod copied_counters;
mod copied_from_exile;
pub mod copies;
mod copies_for_each;
mod copies_of_exiled;
pub mod copies_of_graveyard_cards;
pub mod cost_took;
pub mod costs;
mod costs_that_read_payment;
mod costs_that_take_many;
mod counted_attack_bans;
pub mod counted_casts_and_face_up_exiles;
pub mod counted_counter_costs;
pub mod counted_reductions;
mod counted_this_turn;
pub mod counter_clauses;
pub mod counter_costs;
mod countered_and_activated;
pub mod counters;
pub mod counters_and_shields;
pub mod counters_of;
pub mod craft;
pub mod created_tokens;
pub mod crew_and_day;
pub mod crimes;
pub mod cycling_and_planeswalkers;
pub mod damage;
pub mod damage_and_life;
pub mod damage_at_once;
pub mod damage_life_floors;
mod damage_recipients;
mod damaged_by_carried;
pub mod delayed_triggers;
mod delved_keywords;
pub mod departed_values;
pub mod designations;
mod destroyed_power;
mod destroyed_reveals;
mod detain_and_piles;
pub mod devotion;
mod different_names_exiled;
pub mod dilemmas;
mod discard_counts;
mod discarded_by;
mod discards_and_named_casts;
mod distinct_names_and_keeps;
pub mod do_once;
pub mod door_costs;
pub mod door_counts;
pub mod doors;
pub mod doubled_x_and_exploits;
pub mod dungeons;
pub mod duskmourn_clauses;
pub mod effects_and_piles;
pub mod either_payment;
pub mod eld_casting_mana;
mod eldrazi_aggro;
mod elsewhere;
mod elves;
mod emblem_damage_limits;
pub mod emblems;
pub mod empower_jace;
mod enchanted_by_another;
mod enchanted_players_and_origins;
mod energy;
mod enlists_and_turn_counts;
mod entered_together;
pub mod entering_copies;
pub mod entering_ways;
pub mod entry_choices;
mod entry_counters;
mod epic;
pub mod equip_costs;
pub mod equipment_combat;
pub mod escalate;
mod excepted_copies;
pub mod excess_and_next_copies;
pub mod exempted;
mod exerts_and_named_finds;
pub mod exhaust;
mod exile_for_life;
mod exile_return;
pub mod exiled_and_cast;
pub mod exiled_and_returned;
mod exiled_as_it_enters;
pub mod exiled_by_type;
pub mod expend;
mod exploring;
mod extended_instructions;
mod extra_turn_attacks;
pub mod face_down;
pub mod face_down_looked;
pub mod face_up_costs;
mod first_draw;
mod first_extra_draw;
pub mod first_of_turn;
pub mod first_time;
pub mod forage;
pub mod gains_and_surcharges;
pub mod gift_targets;
mod given_embalm;
pub mod given_rules;
mod given_unearth;
pub mod granted_cascade;
mod granted_prevention;
pub mod granted_storm;
pub mod grants_and_reveals;
mod graveyard_copies_asked_for;
mod graveyard_mana;
mod graveyard_permits;
mod graveyard_plays;
mod graveyard_triggers;
pub mod group_bans;
mod hand_limits_and_untap_emblem;
mod haunt;
mod hone_counters;
pub mod instructions;
pub(crate) mod interactions;
mod investigations;
mod kept_and_restricted;
mod kept_creatures;
mod kept_objects;
pub mod keywords;
mod keywords_that_give_keywords;
pub mod kicked_spells;
pub mod land_copies;
mod land_entry_and_sacrifice;
mod land_mana;
pub mod lasting_counters;
mod lasting_effects;
pub mod lasting_replacements;
pub mod layer_amounts;
pub mod layer_conditions;
mod left_this_way;
mod legendary_spells;
#[expect(
    clippy::module_inception,
    reason = "the rules library's module for a library, CR 401"
)]
pub mod library;
pub mod library_acts;
mod library_statics;
pub mod life;
pub mod life_causes;
mod life_for_colors;
mod life_gain_loss;
pub mod linked;
pub mod linked_emblems_and_wishes;
mod linked_exile_faces;
pub mod linked_search_and_attached;
mod locked_and_returned;
mod looked_casts_and_shares;
mod lose_hold_choose;
mod loyalty_and_exile;
pub mod loyalty_payments;
pub mod mana;
pub mod mana_colors;
mod mana_priced_riders;
mod mana_riders;
mod mana_sources;
pub mod mana_triggers;
mod mana_value_parity;
pub mod manifested_piles;
pub mod memory;
pub mod met_this_turn;
mod modal_rules;
pub mod modal_triggers;
pub mod modified;
pub mod monarch;
pub mod mounted;
pub mod moved_and_equipped;
pub mod moved_and_noted;
pub mod multiplayer;
pub mod mutations_and_cycles;
mod named_groups;
pub mod names_and_origins;
mod next_affinity_and_exiled_mana;
mod next_resolves;
mod no_abilities;
mod nonmana_abilities;
pub mod nth_cast;
mod observed_transforms;
pub mod odd_costs;
mod once_names_and_searches;
pub mod one_event;
pub mod one_object;
pub mod opponent_rules;
pub mod own_colors_and_differences;
pub mod own_costs;
mod own_subtypes;
pub mod owned_deaths;
pub mod owners_choice;
pub mod owners_emblems_and_relics;
mod pack_tactics;
pub mod paid;
mod paid_arrivals;
pub mod paid_instead;
pub mod party;
pub mod pawprints;
mod paying_life;
pub mod permanent_rules;
mod permanent_statics;
mod phasing_in;
pub mod piles;
pub mod piles_and_chosen_permanents;
pub mod pilots;
mod planeswalker_lures;
mod played_from_elsewhere;
pub mod player_counter_triggers;
pub mod plotting;
mod power_costs;
pub mod preserved_references;
mod prevented_this_way;
mod priced_by_targets;
mod processing;
mod proliferating;
pub mod punisher;
mod radiation;
mod random_and_saved_counts;
mod random_returns;
mod read_as_it_applies;
pub mod redirected_tokens_and_capped_damage;
pub mod references;
mod refused_and_exiled_spells;
mod remembered_objects;
pub mod remembered_turn;
pub mod removed_counters;
pub mod replaced_events;
pub mod replaced_moves;
mod replaced_searches_and_counters;
pub mod replacement;
pub mod replicate_counters;
pub mod resolution_effects;
pub mod resolving_choices;
pub mod retarget;
mod returned_and_turned_up;
mod returned_as_creatures;
mod returned_names;
mod returned_transformed;
mod reveal_all_matching;
mod reveal_or_pay;
mod revealed_copies;
mod revealed_names;
mod revealed_power;
pub mod ring_triggers;
pub mod roles;
pub mod rooms;
pub mod rulings;
pub mod sacrificed_modified;
pub mod sacrificed_x;
pub mod scoped_exceptions;
pub mod scry_and_triggers;
pub mod seasons;
mod second_draws_and_other_deaths;
pub mod second_halves;
mod secrets_and_piles;
pub mod sectors;
pub mod shared;
pub mod shared_qualities;
pub mod shields;
pub mod silent_entries;
mod single_targets;
pub mod small_triggers;
mod source_colors;
pub mod source_damage;
pub mod spark_clauses;
pub mod speed;
pub mod spell_control;
pub mod spell_exchanges;
mod spell_grants;
mod spell_mana_values;
pub mod standing_conditions;
mod standing_counts;
mod standing_reads;
pub mod standing_rules;
pub mod statics_reads;
pub mod station;
mod successive_types;
pub mod summons;
mod survival_instructions;
mod swaps_and_mana_value_searches;
mod taken_and_handed_over;
pub mod taken_creatures_and_replaced_losses;
pub mod tallies;
mod target_amounts;
mod target_and_creatures;
mod target_controllers;
mod target_lures;
pub mod target_words;
pub mod targets_and_piles;
pub mod targets_filter;
pub mod targets_together;
pub mod teamwork;
pub mod temples;
mod things_instead;
pub mod this_way;
mod throws;
pub mod tokens;
mod tokens_of_choice;
pub mod tokens_pay;
mod top_card_guess;
mod toxic;
pub mod transforming;
pub mod trigger_clauses;
pub mod trigger_events;
pub mod triggers;
pub mod turn;
pub mod turn_facts;
mod turn_firsts;
pub mod turn_history;
pub mod turn_records;
pub mod turn_totals;
pub mod turned_and_cloaked;
pub mod turned_up;
mod uncycled_cards;
mod unpreventable_instruction;
mod used_modes;
mod vehicle_history;
pub mod villainous_choices;
mod votes;
pub mod watch_clauses;
mod watched_events;
pub mod watched_player;
mod winning_and_losing;
pub mod x_costs;
mod x_counters;
pub mod you_tap;
pub mod your_cards_exiled;
pub mod zone_moves;
pub mod zone_triggers;
pub mod zones;
mod zones_colors_and_counters;

/// The modules' scenarios by the card that has the effect, which the oracles play as
/// that card's. Each module lists its own in its `BY_CARD`, and the keyword modules are
/// in [`keywords::MODULES`]. A module whose `BY_CARD` is missing here fails the
/// `dead_code` lint.
static MODULES: &[&[(&str, &[Scenario])]] = &[
    abilities_asked_for::BY_CARD,
    borrowed_loyalty::BY_CARD,
    exile_return::BY_CARD,
    next_resolves::BY_CARD,
    first_draw::BY_CARD,
    first_extra_draw::BY_CARD,
    ability_costs::BY_CARD,
    ability_shield::BY_CARD,
    opponent_rules::BY_CARD,
    scoped_exceptions::BY_CARD,
    once_names_and_searches::BY_CARD,
    own_subtypes::BY_CARD,
    again::BY_CARD,
    second_draws_and_other_deaths::BY_CARD,
    actions::airbend::BY_CARD,
    actions::assimilate::BY_CARD,
    actions::blight::BY_CARD,
    actions::becomes_aura::BY_CARD,
    actions::bolster::BY_CARD,
    actions::connive::BY_CARD,
    actions::counter::BY_CARD,
    actions::discover::BY_CARD,
    actions::earthbend::BY_CARD,
    actions::endure::BY_CARD,
    actions::explore::BY_CARD,
    actions::fateseal::BY_CARD,
    actions::fight::BY_CARD,
    actions::manifest::BY_CARD,
    actions::manifest_dread::BY_CARD,
    actions::monstrosity::BY_CARD,
    actions::recruit::BY_CARD,
    actions::sacrifice::BY_CARD,
    actions::search::BY_CARD,
    actions::shuffle::BY_CARD,
    actions::tap::BY_CARD,
    actions::transform::BY_CARD,
    adventures::BY_CARD,
    aggregates::BY_CARD,
    amount_costs::BY_CARD,
    amounts::BY_CARD,
    ante::BY_CARD,
    amount_into_hand::BY_CARD,
    attached_bans::BY_CARD,
    attack_parts_and_all_blockers::BY_CARD,
    attached_combat_rules::BY_CARD,
    attack_history::BY_CARD,
    attacked_players::BY_CARD,
    attackers_count::BY_CARD,
    attacking::BY_CARD,
    bans_and_partial_prevention::BY_CARD,
    barred_attacks::BY_CARD,
    counted_attack_bans::BY_CARD,
    counted_this_turn::BY_CARD,
    barred_hands::BY_CARD,
    hand_limits_and_untap_emblem::BY_CARD,
    hone_counters::BY_CARD,
    base_power::BY_CARD,
    read_as_it_applies::BY_CARD,
    revealed_copies::BY_CARD,
    reveal_all_matching::BY_CARD,
    battlefield_or_hand::BY_CARD,
    battlefront::BY_CARD,
    zones_colors_and_counters::BY_CARD,
    chosen_counters_and_x_sacrifices::BY_CARD,
    bending::BY_CARD,
    bottomed_and_prey::BY_CARD,
    blighted_lands::BY_CARD,
    block_triggers::BY_CARD,
    equipment_combat::BY_CARD,
    blocking_permissions::BY_CARD,
    cases_and_combats::BY_CARD,
    causes_and_batches::BY_CARD,
    casting::BY_CARD,
    casting::FOR_COUNTERS,
    casting::PERMISSIONS,
    casting::COLORLESS_AS_COLOR,
    casting::PLAYS,
    casting::SNEAK_PERMITS,
    casting::DURING_NEXT_TURN,
    casting::NEXT_SPELL_FLASH,
    casting::NEXT_SPELL_STORM,
    casting::SPELL_GRANTS,
    clues_and_found::BY_CARD,
    investigations::BY_CARD,
    kept_creatures::BY_CARD,
    clashes_and_granters::BY_CARD,
    countered_and_activated::BY_CARD,
    choices::BY_CARD,
    chosen_blocks::BY_CARD,
    constrained_choices::BY_CARD,
    chosen::BY_CARD,
    coins::BY_CARD,
    combat::BY_CARD,
    combat_and_exile::BY_CARD,
    combat_costs::BY_CARD,
    copies_of_exiled::BY_CARD,
    combat_damage_dealt::BY_CARD,
    combat_history::BY_CARD,
    combat_roles::BY_CARD,
    continuous::BY_CARD,
    become_treasures::BY_CARD,
    attach_and_instruct::BY_CARD,
    resolution_effects::BY_CARD,
    top_card_guess::BY_CARD,
    becoming_attached::BY_CARD,
    control_changes::BY_CARD,
    copied_counters::BY_CARD,
    copied_from_exile::BY_CARD,
    copies::BY_CARD,
    copies_for_each::BY_CARD,
    land_copies::BY_CARD,
    land_entry_and_sacrifice::BY_CARD,
    land_mana::BY_CARD,
    cost_took::BY_CARD,
    preserved_references::BY_CARD,
    costs::BY_CARD,
    costs_that_read_payment::BY_CARD,
    costs_that_take_many::BY_CARD,
    counter_clauses::BY_CARD,
    counted_counter_costs::BY_CARD,
    counter_costs::BY_CARD,
    counters::BY_CARD,
    counters_and_shields::BY_CARD,
    counters_of::BY_CARD,
    craft::BY_CARD,
    crew_and_day::BY_CARD,
    crimes::BY_CARD,
    damage::BY_CARD,
    damage_and_life::BY_CARD,
    damage_at_once::BY_CARD,
    damage_life_floors::BY_CARD,
    delayed_triggers::BY_CARD,
    owners_choice::BY_CARD,
    departed_values::BY_CARD,
    dilemmas::BY_CARD,
    instructions::BY_CARD,
    watched_player::BY_CARD,
    enchanted_players_and_origins::BY_CARD,
    phasing_in::BY_CARD,
    graveyard_permits::BY_CARD,
    graveyard_plays::BY_CARD,
    legendary_spells::BY_CARD,
    survival_instructions::BY_CARD,
    swaps_and_mana_value_searches::BY_CARD,
    trigger_clauses::BY_CARD,
    trigger_events::BY_CARD,
    you_tap::BY_CARD,
    one_event::BY_CARD,
    turn_totals::BY_CARD,
    designations::BY_CARD,
    devotion::BY_CARD,
    do_once::BY_CARD,
    doubled_x_and_exploits::BY_CARD,
    dungeons::BY_CARD,
    completed_dungeons::BY_CARD,
    checks_and_targeting::BY_CARD,
    either_payment::BY_CARD,
    energy::BY_CARD,
    enlists_and_turn_counts::BY_CARD,
    eldrazi_aggro::BY_CARD,
    elsewhere::BY_CARD,
    elves::BY_CARD,
    equip_costs::BY_CARD,
    emblem_damage_limits::BY_CARD,
    emblems::BY_CARD,
    ring_triggers::BY_CARD,
    proliferating::BY_CARD,
    replaced_searches_and_counters::BY_CARD,
    entering_copies::BY_CARD,
    entry_choices::BY_CARD,
    exerts_and_named_finds::BY_CARD,
    exhaust::BY_CARD,
    exiled_and_returned::BY_CARD,
    chosen_on_return::BY_CARD,
    exiled_and_cast::BY_CARD,
    random_returns::BY_CARD,
    exile_for_life::BY_CARD,
    linked_exile_faces::BY_CARD,
    uncycled_cards::BY_CARD,
    unpreventable_instruction::BY_CARD,
    used_modes::BY_CARD,
    returned_and_turned_up::BY_CARD,
    returned_as_creatures::BY_CARD,
    returned_transformed::BY_CARD,
    returned_names::BY_CARD,
    reveal_or_pay::BY_CARD,
    extended_instructions::BY_CARD,
    copies_of_graveyard_cards::BY_CARD,
    exiled_as_it_enters::BY_CARD,
    your_cards_exiled::BY_CARD,
    delved_keywords::BY_CARD,
    exiled_by_type::BY_CARD,
    destroyed_reveals::BY_CARD,
    left_this_way::BY_CARD,
    processing::BY_CARD,
    expend::BY_CARD,
    exploring::BY_CARD,
    extra_turn_attacks::BY_CARD,
    face_down::BY_CARD,
    face_down_looked::BY_CARD,
    face_up_costs::BY_CARD,
    cloaks_and_exiles::BY_CARD,
    counted_casts_and_face_up_exiles::BY_CARD,
    counted_reductions::BY_CARD,
    first_of_turn::BY_CARD,
    turn_firsts::BY_CARD,
    nth_cast::BY_CARD,
    first_time::BY_CARD,
    forage::BY_CARD,
    attack_permissions::BY_CARD,
    casting_permits::BY_CARD,
    graveyard_mana::BY_CARD,
    graveyard_triggers::BY_CARD,
    gift_targets::BY_CARD,
    teamwork::BY_CARD,
    cant_be_attacked::BY_CARD,
    permanent_rules::BY_CARD,
    awaken::BY_CARD,
    barred_counters::BY_CARD,
    random_and_saved_counts::BY_CARD,
    villainous_choices::BY_CARD,
    votes::BY_CARD,
    given_embalm::BY_CARD,
    pack_tactics::BY_CARD,
    given_unearth::BY_CARD,
    graveyard_copies_asked_for::BY_CARD,
    given_rules::BY_CARD,
    grants_and_reveals::BY_CARD,
    group_bans::BY_CARD,
    mana_colors::BY_CARD,
    mana_value_parity::BY_CARD,
    gains_and_surcharges::BY_CARD,
    granted_prevention::BY_CARD,
    granted_cascade::BY_CARD,
    granted_storm::BY_CARD,
    empower_jace::BY_CARD,
    sectors::BY_CARD,
    entered_together::BY_CARD,
    entering_ways::BY_CARD,
    secrets_and_piles::BY_CARD,
    interactions::BY_CARD,
    companions::BY_CARD,
    kept_and_restricted::BY_CARD,
    kept_objects::BY_CARD,
    kicked_spells::BY_CARD,
    attached_auras::BY_CARD,
    enchanted_by_another::BY_CARD,
    layer_amounts::BY_CARD,
    successive_types::BY_CARD,
    layer_conditions::BY_CARD,
    library::BY_CARD,
    library_acts::BY_CARD,
    library_statics::BY_CARD,
    color_refusals::BY_CARD,
    prevented_this_way::BY_CARD,
    life::BY_CARD,
    life_causes::BY_CARD,
    life_for_colors::BY_CARD,
    paying_life::BY_CARD,
    linked::BY_CARD,
    loyalty_and_exile::BY_CARD,
    locked_and_returned::BY_CARD,
    memory::BY_CARD,
    vehicle_history::BY_CARD,
    met_this_turn::BY_CARD,
    damage_recipients::BY_CARD,
    damaged_by_carried::BY_CARD,
    watched_events::BY_CARD,
    carried_deaths_and_attacks::BY_CARD,
    excess_and_next_copies::BY_CARD,
    mana::BY_CARD,
    mana_priced_riders::BY_CARD,
    mana_riders::BY_CARD,
    played_from_elsewhere::BY_CARD,
    mana_sources::BY_CARD,
    next_affinity_and_exiled_mana::BY_CARD,
    mana_triggers::BY_CARD,
    announced_costs::BY_CARD,
    escalate::BY_CARD,
    modal_rules::BY_CARD,
    commander_modes::BY_CARD,
    modal_triggers::BY_CARD,
    modified::BY_CARD,
    loyalty_payments::BY_CARD,
    monarch::BY_CARD,
    mounted::BY_CARD,
    refused_and_exiled_spells::BY_CARD,
    remembered_objects::BY_CARD,
    moved_and_equipped::BY_CARD,
    multiplayer::BY_CARD,
    named_groups::BY_CARD,
    mutations_and_cycles::BY_CARD,
    discard_counts::BY_CARD,
    discarded_by::BY_CARD,
    discards_and_named_casts::BY_CARD,
    names_and_origins::BY_CARD,
    revealed_names::BY_CARD,
    revealed_power::BY_CARD,
    no_abilities::BY_CARD,
    nonmana_abilities::BY_CARD,
    throws::BY_CARD,
    toxic::BY_CARD,
    keywords_that_give_keywords::BY_CARD,
    one_object::BY_CARD,
    own_colors_and_differences::BY_CARD,
    own_costs::BY_CARD,
    owned_deaths::BY_CARD,
    owners_emblems_and_relics::BY_CARD,
    paid::BY_CARD,
    paid_instead::BY_CARD,
    eld_casting_mana::BY_CARD,
    party::BY_CARD,
    pawprints::BY_CARD,
    piles::BY_CARD,
    piles_and_chosen_permanents::BY_CARD,
    planeswalker_lures::BY_CARD,
    effects_and_piles::BY_CARD,
    plotting::BY_CARD,
    pilots::BY_CARD,
    player_counter_triggers::BY_CARD,
    redirected_tokens_and_capped_damage::BY_CARD,
    taken_creatures_and_replaced_losses::BY_CARD,
    references::BY_CARD,
    replaced_events::BY_CARD,
    replaced_moves::BY_CARD,
    seasons::BY_CARD,
    replacement::BY_CARD,
    replicate_counters::BY_CARD,
    resolving_choices::BY_CARD,
    retarget::BY_CARD,
    roles::BY_CARD,
    rooms::BY_CARD,
    lasting_counters::BY_CARD,
    lasting_effects::BY_CARD,
    lasting_replacements::BY_CARD,
    doors::BY_CARD,
    door_counts::BY_CARD,
    door_costs::BY_CARD,
    behold_and_anchors::BY_CARD,
    beheld_and_exiled::BY_CARD,
    second_halves::BY_CARD,
    rulings::BY_CARD,
    sacrificed_modified::BY_CARD,
    sacrificed_x::BY_CARD,
    shared::BY_CARD,
    shared_qualities::BY_CARD,
    speed::BY_CARD,
    radiation::BY_CARD,
    spell_control::BY_CARD,
    spell_exchanges::BY_CARD,
    excepted_copies::BY_CARD,
    exempted::BY_CARD,
    standing_conditions::BY_CARD,
    standing_counts::BY_CARD,
    standing_reads::BY_CARD,
    shields::BY_CARD,
    silent_entries::BY_CARD,
    chaos_and_replicas::BY_CARD,
    single_targets::BY_CARD,
    small_triggers::BY_CARD,
    spell_grants::BY_CARD,
    spell_mana_values::BY_CARD,
    standing_rules::BY_CARD,
    statics_reads::BY_CARD,
    station::BY_CARD,
    moved_and_noted::BY_CARD,
    summons::BY_CARD,
    tallies::BY_CARD,
    taken_and_handed_over::BY_CARD,
    target_amounts::BY_CARD,
    target_and_creatures::BY_CARD,
    destroyed_power::BY_CARD,
    target_controllers::BY_CARD,
    priced_by_targets::BY_CARD,
    power_costs::BY_CARD,
    target_lures::BY_CARD,
    target_words::BY_CARD,
    temples::BY_CARD,
    this_way::BY_CARD,
    permanent_statics::BY_CARD,
    turn_facts::BY_CARD,
    lose_hold_choose::BY_CARD,
    punisher::BY_CARD,
    turn_history::BY_CARD,
    turn_records::BY_CARD,
    created_tokens::BY_CARD,
    zone_moves::BY_CARD,
    turned_and_cloaked::BY_CARD,
    manifested_piles::BY_CARD,
    detain_and_piles::BY_CARD,
    turned_up::BY_CARD,
    odd_costs::BY_CARD,
    remembered_turn::BY_CARD,
    cast_from_anywhere::BY_CARD,
    cast_memory::BY_CARD,
    removed_counters::BY_CARD,
    caps_and_thresholds::BY_CARD,
    targets_and_piles::BY_CARD,
    targets_filter::BY_CARD,
    targets_together::BY_CARD,
    linked_emblems_and_wishes::BY_CARD,
    entry_counters::BY_CARD,
    commander_casts::BY_CARD,
    linked_search_and_attached::BY_CARD,
    looked_casts_and_shares::BY_CARD,
    different_names_exiled::BY_CARD,
    distinct_names_and_keeps::BY_CARD,
    tokens::BY_CARD,
    things_instead::BY_CARD,
    winning_and_losing::BY_CARD,
    tokens_of_choice::BY_CARD,
    tokens_pay::BY_CARD,
    transforming::BY_CARD,
    observed_transforms::BY_CARD,
    triggers::BY_CARD,
    turn::BY_CARD,
    x_costs::BY_CARD,
    x_counters::BY_CARD,
    zone_triggers::BY_CARD,
    zones::BY_CARD,
    duskmourn_clauses::BY_CARD,
    source_colors::BY_CARD,
    source_damage::BY_CARD,
    spark_clauses::BY_CARD,
    scry_and_triggers::BY_CARD,
    cycling_and_planeswalkers::BY_CARD,
    cipher::BY_CARD,
    haunt::BY_CARD,
    epic::BY_CARD,
    watch_clauses::BY_CARD,
    life_gain_loss::BY_CARD,
    paid_arrivals::BY_CARD,
];

/// The scenarios by the card that has the effect, as a card's own are listed
/// ([`crate::SCENARIOS`]).
pub fn by_card() -> impl Iterator<Item = (&'static str, &'static [Scenario])> {
    MODULES
        .iter()
        .chain(keywords::MODULES)
        .flat_map(|module| module.iter().copied())
}
