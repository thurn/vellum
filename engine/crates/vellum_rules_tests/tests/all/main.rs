#![allow(
    clippy::wildcard_enum_match_arm,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::disallowed_methods
)]

//! Engine tests, driven through `next` and `apply` with test-only cards.
//!
//! The tests set games up as a caller of the facade does, with the kernel's names beside the
//! rules' own, so `facade` below is the facade plus the kernel modules it keeps to itself.
//! They live here, outside the library, so that an edit to a test recompiles only these tests
//! and not the 60,000 lines of `vellum_rules` they call.

mod abilities_away;
mod ability_removal;
mod ability_shield;
mod act_triggers;
mod activated_and_transformed;
mod activated_defending_player;
mod activation_costs;
mod activation_limits;
mod activation_locks;
mod added_combat;
mod added_to_types;
mod adventures;
mod affinity;
mod aggregates;
mod aggregates_least;
mod aimed_first_costs;
mod airbend;
mod all_names;
mod alternative_cost_rule;
mod amass;
mod ante;
mod ante_owners;
mod any_color_costs;
mod any_counters;
mod any_number_costs;
mod any_target;
mod any_type_mana;
mod artifact_or_color_protection;
mod assimilate;
mod assist;
mod attach_each_token;
mod attach_then_read;
mod attached_durations;
mod attached_hosts;
mod attack_keywords;
mod attackers_count;
mod attacking_doesnt_tap;
mod attacking_groups;
mod attractions;
mod aura_host_rules;
mod banded_with;
mod banned;
mod barred_counters;
mod batched_storm;
mod batched_targeting;
mod batched_triggers;
mod battles;
mod beam_me_up;
mod beam_me_up_grants;
mod behold_and_anchors;
mod behold_and_exile;
mod behold_forms;
mod behold_many;
mod bends;
mod bestow;
mod blight;
mod blitz;
mod block_keywords;
mod block_powers;
mod block_triggers;
mod blocked_by;
mod boasts;
mod bolster;
mod borrowed_at_once;
mod borrowed_from_permanents;
mod borrowed_protection;
mod bottom_draws;
mod canal_attack;
mod cancel_delayed;
mod cant_be_countered_target;
mod cant_be_enchanted;
mod cant_be_equipped;
mod cant_be_sacrificed;
mod cant_be_targeted_by_only;
mod cant_gain_life;
mod cant_phase_in;
mod cant_phase_out;
mod cant_play_lands;
mod cant_transform;
mod capabilities;
mod cards_with_cycling;
mod cascade;
mod cast;
mod cast_another;
mod cast_conditions;
mod cast_copies;
mod cast_copies_replaced;
mod cast_limit;
mod cast_limits;
mod cast_only_from;
mod cast_parity;
mod cast_shared_types;
mod cast_targets;
mod cast_triggers;
mod cast_with_objects;
mod cast_zone;
mod casting;
mod casting_grants;
mod casting_permissions;
mod champion;
mod changed_sides;
mod cheaper_permission;
mod choices_edges;
mod choose_cards;
mod chosen;
mod chosen_cast_lock;
mod chosen_color_costs;
mod chosen_color_mana;
mod chosen_filters;
mod chosen_hand_size;
mod chosen_lands;
mod chosen_players;
mod chosen_players_offers;
mod class_level;
mod class_protection;
mod cleave;
mod coins;
mod collect_evidence;
mod colored_becomes;
mod colored_mana;
mod colorless_as_color;
mod colorless_protection;
mod colorless_restricted_mana;
mod colors_could_produce;
mod colors_spent;
mod combat;
mod combat_requirements;
mod combat_triggers;
mod companion;
mod companion_rules;
mod compleated;
mod conditional_alternative_cost;
mod conditional_mana;
mod conditional_player_rules;
mod conniving;
mod conspire_by_zone;
mod consumed_price_mana;
mod control_changes;
mod controlled_apart;
mod converted;
mod convoke;
mod copied_counters;
mod copies_for_every_target;
mod copies_for_others;
mod copies_of_all_controlled;
mod copies_of_this;
mod copies_offered;
mod copy_changeling;
mod copy_durations;
mod copy_left_graveyard;
mod copy_noncreature;
mod cost_clauses;
mod cost_slots;
mod costly_mana;
mod could_produce_type;
mod countdowns;
mod counted_added_mana;
mod counted_entries;
mod counted_names;
mod counted_prices;
mod counter_durations;
mod counter_each;
mod counter_growth;
mod counter_mana;
mod counter_protection;
mod counter_removed;
mod counter_replacements;
mod counter_stacks;
mod counter_total_stacks;
mod counter_total_targets;
mod counter_unless_hand;
mod countered_controller;
mod counters_anywhere;
mod counters_for_less;
mod counters_for_mana;
mod counters_put;
mod counters_taken_back;
mod craft;
mod craft_kinds;
mod craft_materials;
mod creature_mana;
mod creatures_enter_by_mana;
mod crew_ban;
mod crew_triggers;
mod crewed_this;
mod crimes;
mod cycling_triggers;
mod damage_additions;
mod damage_after_mana;
mod damage_as_wither;
mod damage_by_one_or_more;
mod damage_counters;
mod damage_dealer;
mod damage_dealt_to;
mod damage_heals_prior;
mod damage_less;
mod damage_life_floor;
mod damage_sacrifices;
mod damage_to_player;
mod damage_to_you;
mod damage_totals;
mod damaged_by_host;
mod damaged_dead;
mod dash;
mod day_night;
mod dealt_back_if;
mod dealt_damage;
mod decayed_enlist;
mod defender_of_damage;
mod defender_waiver;
mod defined_toughness;
mod delayed;
mod delayed_dies_counters;
mod delayed_if;
mod delayed_leaves_this_turn;
mod delayed_while_tapped;
mod delved_keywords;
mod departed_abilities;
mod departed_choice;
mod departed_toughness;
mod designations;
mod destruction_replaced;
mod devoid;
mod devotion_condition;
mod devotion_haktos;
mod devoured;
mod dice;
mod dies_keywords;
mod different_colors;
mod different_names;
mod dilemmas;
mod discard;
mod discard_batches;
mod discarded_by;
mod discarded_to_library;
mod distinct_targets;
mod disturb;
mod divide;
mod divided_amount;
mod divided_damage;
mod do_once_triggers;
mod draw_limit;
mod drawn;
mod draws_first_extra;
mod dungeon_completion;
mod dungeons;
mod each_draw_replaced;
mod each_may_pay_mana;
mod each_player_order;
mod earthbend;
mod echo;
mod edicts;
mod effects;
mod either_cost;
mod emblem_mana;
mod emblem_parts;
mod emblem_statics;
mod emblem_steps;
mod empower_jace;
mod enchanted_player;
mod encore;
mod endure;
mod energy_price_mana;
mod entering;
mod entering_together;
mod enters_counters;
mod entry_choices;
mod entry_choices_amplify_tribute;
mod entry_choices_counters;
mod entry_conditions;
mod entry_counter_kinds;
mod entry_life;
mod escalate;
mod escape;
mod evasion;
mod events;
mod every_creature_type;
mod exact_life_loss;
mod exchanged_text;
mod exert;
mod exhaust_again;
mod exile_before_shuffle;
mod exile_this_costs;
mod exile_until_leaves;
mod exiled_from_graveyard;
mod exiled_piles;
mod expend;
mod exploring;
mod extra_payments;
mod face_down;
mod face_down_effects;
mod face_up_mana;
mod fight;
mod finality;
mod firebending;
mod first_and_next_costs;
mod first_cast_grant;
mod first_cast_keywords;
mod first_power_ups;
mod first_printed;
mod first_time_triggers;
mod flashback;
mod floating_triggers;
mod forecast_stops;
mod foretelling;
mod foretelling_by_effects;
mod forms_turned_face_up;
mod free_play;
mod freerunning_readers;
mod from_among;
mod full_text_of_graveyard_top;
mod gained_in_exile;
mod gained_player_protection;
mod game;
mod game_locks;
mod gift;
mod given_casualty;
mod given_conspire;
mod given_evoke;
mod given_madness;
mod given_ninjutsu;
mod given_rebound;
mod given_sticker_kicker;
mod granted_flashback;
mod granted_keyed_costs;
mod granted_land_plays;
mod granted_library_top;
mod granted_life_mana;
mod granted_look;
mod granted_player_rules;
mod granted_prevention;
mod granted_spell_costs;
mod granted_sunburst;
mod granted_to_others;
mod granted_triggers;
mod granted_upkeep;
mod grants;
mod graveyard_abilities;
mod graveyard_costs;
mod graveyard_identities;
mod graveyard_mana;
mod graveyard_order;
mod graveyard_return;
mod graveyard_targets;
mod graveyard_triggers;
mod graveyard_types;
mod graveyards_among;
mod greatest_power;
mod grouped_triggers;
mod hand_activation;
mod hand_mana;
mod hand_size;
mod handed_over_for_damage;
mod harmonize;
mod hexproof_planeswalkers;
mod hexproof_stun;
mod hideaway;
mod host_colors;
mod identical_triggers;
mod invariants;
mod join_forces;
mod keep_by_type;
mod keep_in_hand_shuffle_rest;
mod keep_tapped;
mod kept_counters;
mod kept_mana_in_colors;
mod kept_objects;
mod kept_permanents;
mod kept_restricted_mana;
mod keyed_costs_table;
mod keyword_loss;
mod kicked_mana;
mod kicked_targets;
mod land_faces;
mod land_plays;
mod land_types;
mod large_numbers;
mod lasting_entry_counters;
mod layer_amounts;
mod layer_amounts_chosen;
mod layer_inputs;
mod layer_players;
mod layer_sets;
mod leave_stack;
mod left_this_way;
mod lent;
mod lent_by_permanents;
mod lent_by_target;
mod lent_carried;
mod lent_library_top;
mod lent_once;
mod lethal_by_power;
mod lethal_from_one_source;
mod library;
mod library_actions;
mod library_looked;
mod library_put;
mod library_search_ban;
mod library_top;
mod library_top_condition;
mod library_top_x;
mod lich;
mod life_costs;
mod life_gain_triggers;
mod life_lost;
mod life_price_mana;
mod life_to_activate;
mod limited_price_mana;
mod link_exiled;
mod linked_casts;
mod linked_exile;
mod linked_mana_value;
mod listed_creature_types;
mod lose_unspent_mana;
mod loyalty_triggers;
mod loyalty_twice;
mod madness;
mod magecraft;
mod mana_ability_activated;
mod mana_ability_resolves;
mod mana_for_chosen_player;
mod mana_in_its_colors;
mod mana_limited;
mod mana_riders;
mod mana_snow;
mod mana_snow_spells;
mod mana_sources;
mod mana_spent;
mod mana_stacks;
mod mana_symbols;
mod manifest;
mod many_layers;
mod many_modal_targets;
mod matching_durations;
mod may_pay;
mod mayhem;
mod merged_graveyard;
mod mill_costs;
mod miracle;
mod miracle_given;
mod mobilize;
mod modal;
mod mode_ranges;
mod modes_by_x;
mod modified;
mod monocolored_hybrid;
mod monstrosity;
mod morph_rules;
mod most_permanents;
mod move_all_counters;
mod mulligan;
mod mulligan_action;
mod multiplayer;
mod must_target;
mod named;
mod named_activation_locks;
mod named_entering;
mod names_by_each_player;
mod names_cast_this_turn;
mod namesakes;
mod next_affinity;
mod next_damage_event;
mod next_enter;
mod next_resolve;
mod next_storm;
mod next_time;
mod ninjutsu;
mod no_mana_cost;
mod noncombat_damage_taken;
mod objects_beside_costs;
mod off_battlefield_static;
mod omen;
mod once_a_turn_offers;
mod once_each_turn;
mod once_each_turn_plays;
mod one_color_each_on_x;
mod one_loyalty;
mod one_of_each;
mod opening_hand;
mod opponent_counts;
mod opponents_activate;
mod optional_draws;
mod other_alternative;
mod other_creatures_cant_attack;
mod other_creatures_shield;
mod other_graveyards;
mod other_than;
mod others_lands;
mod outlet_payment;
mod outlet_prices;
mod outnumbered;
mod own_color_mana;
mod own_colors;
mod own_costs;
mod owned_in_exile;
mod paid;
mod paid_entry;
mod paid_life_mana;
mod paid_targets;
mod paid_to_end;
mod party;
mod pay_life_in_turns;
mod payment;
mod phase_out_unchosen;
mod phasing;
mod phasing_keyword;
mod phyrexian;
mod phyrexian_beside_colors;
mod play_limits;
mod player_counter_triggers;
mod player_counters;
mod player_poison_and_mana;
mod plotting;
mod poison;
mod populate_attacking;
mod power_parity;
mod preparation;
mod prevented_by_a_target;
mod prevented_counted;
mod prevented_for_a_counter;
mod prevented_for_counters;
mod prevented_some;
mod prevented_source_draws;
mod prevented_to_distribute;
mod prevented_to_shuffle;
mod processing;
mod produced_mana;
mod proliferate;
mod protection_from_own_colors;
mod prowl;
mod pt_counters;
mod put_on_bottom_instead;
mod put_onto_battlefield_by;
mod quality_protection;
mod radiation;
mod random_piles;
mod random_target_costs;
mod read_ahead;
mod reconfigure;
mod recover;
mod redirect_from_permanent;
mod redirect_next_damage;
mod redirect_to_this;
mod reduced_costs;
mod reducing_costs;
mod reflexive;
mod regenerates_if_destroyed;
mod regeneration;
mod remembered_mana;
mod renown;
mod reorder_graveyard;
mod repeat;
mod repeat_if_paid;
mod repeat_modes;
mod repeated_costs;
mod replace;
mod replay;
mod replicate;
mod resolved_names;
mod resolving_mana;
mod restricted_mana;
mod restricted_product;
mod retarget;
mod retarget_linked;
mod retrace;
mod returning_choices;
mod reveal_cost_choice;
mod reveal_hand_instead;
mod reveal_mana;
mod reveal_morph;
mod reveal_until;
mod revealed_hand;
mod revealed_top;
mod reveals_from_hands;
mod revolt;
mod ring;
mod rooms;
mod rules;
mod sacrifice_costs;
mod sacrifice_mana;
mod sacrifice_triggers;
mod sacrificed_power;
mod sacrificed_types;
mod saddle;
mod saga;
mod scried;
mod search;
mod search_one_of_each;
mod search_zones;
mod second_main;
mod secret_choices;
mod secret_numbers_kept;
mod sectors;
mod self_counters;
mod self_shuffle;
mod set_creature_type;
mod shadow;
mod shared_card_types;
mod shared_color_costs;
mod shared_damage_choice;
mod shared_names;
mod shared_next_time;
mod shared_shield;
mod shared_shield_source;
mod shared_zones;
mod shield_counters;
mod shields;
mod shroud;
mod signed_pt;
mod single_graveyard_costs;
mod skip_untap;
mod skipped_phases;
mod smallest_library;
mod sneak;
mod sneak_permits;
mod sole_target;
mod soulbond;
mod source_durations;
mod source_shield;
mod special_actions;
mod speed;
mod spell_card_types;
mod spell_costs;
mod spell_shield;
mod spells_cast_numbers;
mod spend_color_as;
mod spend_only_as;
mod spent_on_anything_else;
mod splice;
mod splice_costs;
mod split_second;
mod stack_abilities;
mod stack_creation;
mod stack_departures;
mod stack_sources;
mod stacked_choosers;
mod stacked_durations;
mod stacks;
mod stall;
mod started_again;
mod stat_filters;
mod static_abilities;
mod statics_elsewhere;
mod station;
mod stax;
mod sticker_abilities;
mod sticker_names;
mod sticker_queries;
mod stickers;
mod strive;
mod stun_targets;
mod subgames;
mod subtype_protection;
mod surveil;
mod suspected;
mod suspend;
mod suspended;
mod taken_costs;
mod tallies;
mod tap_sharing_type;
mod tap_triggers;
mod tapped_for_mana;
mod tapped_source;
mod taps_x_for_mana;
mod target_chosen_by_another;
mod target_costs;
mod target_life;
mod targeted_by_ability;
mod targets_chosen;
mod targets_filter;
mod teamwork;
mod that_player;
mod their_hand;
mod this_ability;
mod thrice_each_turn;
mod throw;
mod time_travel;
mod times_kicked_of;
mod together;
mod token_arrival;
mod token_creator;
mod tokens_roles;
mod trackers;
mod trap_tallies;
mod triggers;
mod turn_deeds;
mod turn_history;
mod turn_notes;
mod turn_plan;
mod turn_points;
mod twice_each_turn;
mod typed_face_down;
mod unattach_from_source;
mod unattached_from;
mod uncovered_clauses;
mod undefined_costs;
mod unless_discards;
mod unpaid_and_borrowed;
mod unspent_of_color;
mod untap_chosen;
mod untap_costs;
mod untargetable_host;
mod until_player_casts;
mod upkeep_actions;
mod upkeep_costs;
mod upkeep_mana;
mod upkeep_payments;
mod villainous_choices;
mod votes;
mod votes_for_objects;
mod ward;
mod warp;
mod waterbend;
mod widths;
mod world_rule;
mod would_destroy;
mod x_mana;
mod x_of_two_colors;
mod xvalues;
mod you_targeted;
mod zero_loyalty;
mod zone_prohibitions;

mod facade {
    pub use vellum_kernel::{
        PlayerSet, bitboard, chance, decision, filter, fixed, ids, observation, state, table, zone,
    };
    pub use vellum_kernel::{
        bitboard::Bitboard,
        copiable::additions,
        decision::{
            Answers, Candidates, Choice, Decision, DecisionKind, Opt, Outcome, Replay, StallReason,
            Step,
        },
        ids::{Seat, Slot},
        layout::{Large, Layout, Small},
        observation::Observation,
        profile::{Payment, Profile},
        rng,
        state::{State, TurnStep},
        table::{CardTable, Decklist, GameTable},
    };
    pub use vellum_rules::*;

    /// Dispatches `next` and `apply` to `vellum_engine`'s pre-compiled concrete entry points
    /// (`vellum_engine::small` and `vellum_engine::large`) so this opt-level-0 test crate does
    /// not monomorphize the generic rules engine itself and runs rules code at opt-level 1.
    pub trait ConcreteLayout: Layout {
        fn next(
            state: &mut State<Self>,
            table: &GameTable,
            scratch: &mut Scratch<Self>,
            answers: &mut dyn Answers<Self>,
        ) -> Step<Self>;

        fn apply(
            state: &mut State<Self>,
            table: &GameTable,
            scratch: &mut Scratch<Self>,
            answers: &mut dyn Answers<Self>,
            choice: Choice,
        );
    }

    impl ConcreteLayout for Small {
        fn next(
            state: &mut State<Self>,
            table: &GameTable,
            scratch: &mut Scratch<Self>,
            answers: &mut dyn Answers<Self>,
        ) -> Step<Self> {
            vellum_engine::small::next(state, table, scratch, answers)
        }

        fn apply(
            state: &mut State<Self>,
            table: &GameTable,
            scratch: &mut Scratch<Self>,
            answers: &mut dyn Answers<Self>,
            choice: Choice,
        ) {
            vellum_engine::small::apply(state, table, scratch, answers, choice);
        }
    }

    impl ConcreteLayout for Large {
        fn next(
            state: &mut State<Self>,
            table: &GameTable,
            scratch: &mut Scratch<Self>,
            answers: &mut dyn Answers<Self>,
        ) -> Step<Self> {
            vellum_engine::large::next(state, table, scratch, answers)
        }

        fn apply(
            state: &mut State<Self>,
            table: &GameTable,
            scratch: &mut Scratch<Self>,
            answers: &mut dyn Answers<Self>,
            choice: Choice,
        ) {
            vellum_engine::large::apply(state, table, scratch, answers, choice);
        }
    }

    pub fn next<L: ConcreteLayout>(
        state: &mut State<L>,
        table: &GameTable,
        scratch: &mut Scratch<L>,
        answers: &mut dyn Answers<L>,
    ) -> Step<L> {
        L::next(state, table, scratch, answers)
    }

    pub fn apply<L: ConcreteLayout>(
        state: &mut State<L>,
        table: &GameTable,
        scratch: &mut Scratch<L>,
        answers: &mut dyn Answers<L>,
        choice: Choice,
    ) {
        L::apply(state, table, scratch, answers, choice);
    }
}

use std::hash::{DefaultHasher, Hash, Hasher};

use crate::facade::card::{
    Ability, CardDef, Face, ManaColor, ManaCost, ManaSet, Subtype, Subtypes, Supertypes, Types,
};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Observation, Opt, Outcome,
    Replay, Scratch, State, Step, apply, next,
};
use vellum_kernel::format::{
    DeckRoles, Format, FormatRules, Mulligan, SeatRange, StartingLife, StartingPlayer, TeamHands,
    TeamRules, Teams, ZoneRule,
};

const SHARED_ZONES_FORMAT: Format = Format::new(FormatRules {
    zones: ZoneRule::SharedLibraryAndGraveyard,
    mulligan: Mulligan::LondonWithFreeRedraw,
    seats: SeatRange { min: 2, max: 2 },
    starting_life: StartingLife::Each(20),
    decks: DeckRoles::SharedLibrary,
    minimum_deck: None,
    maximum_sideboard: 0,
    commander_damage: None,
    poison: 10,
    starts: StartingPlayer::PlayOrDraw,
    teams: Teams::None,
});

const COMMANDER_FORMAT: Format = Format::new(FormatRules {
    zones: ZoneRule::PerPlayer,
    mulligan: Mulligan::London,
    seats: SeatRange { min: 2, max: 6 },
    starting_life: StartingLife::Each(40),
    decks: DeckRoles::CommanderLibraryAndCompanion,
    minimum_deck: None,
    maximum_sideboard: 1,
    commander_damage: Some(21),
    poison: 10,
    starts: StartingPlayer::PlayOrDraw,
    teams: Teams::None,
});

/// Four players in teams of two, P0 and P1 against P2 and P3, with every option off: only who is
/// whose opponent differs from a free-for-all game.
#[allow(dead_code, reason = "a fixture for the tests of each rule about teams")]
const TEAMS_FORMAT: Format = Format::new(FormatRules {
    seats: SeatRange { min: 4, max: 4 },
    decks: DeckRoles::Library,
    maximum_sideboard: 0,
    teams: Teams::Of(TeamRules {
        of_seat: [0, 0, 1, 1, 0, 0],
        shared_turns: false,
        shared_totals: false,
        leaders: [false; crate::facade::ids::Seat::MAX],
        hands: TeamHands::Hidden,
        first_team_skips_draw: false,
        deploy_creatures: false,
    }),
    ..Format::CONSTRUCTED.rules()
});

fn fixture_slots<S: crate::facade::ids::SlotId>(
    set: crate::facade::bitboard::Bitboard<S>,
) -> impl Iterator<Item = S> {
    S::all().filter(move |&slot| set.contains(slot))
}

pub(crate) static LAND: CardDef = CardDef {
    name: "Test Land",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        supertypes: Supertypes::BASIC,
        types: Types::LAND,
        subtypes: crate::facade::card::SubtypeWords::new(Subtypes::of(&[Subtype::Plains])),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::White))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

pub(crate) static DUAL: CardDef = CardDef {
    name: "Test Dual",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        subtypes: crate::facade::card::SubtypeWords::new(Subtypes::of(&[
            Subtype::Plains,
            Subtype::Island,
        ])),
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

pub(crate) static LEGEND: CardDef = CardDef {
    name: "Test Legend",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        supertypes: Supertypes::LEGENDARY,
        types: Types::LAND,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Black mana, which no test land makes.
const UNPAYABLE: ManaCost = ManaCost::new(0, [0, 0, 1, 0, 0, 0]);

/// Nonland cards no test land can pay for: they only sit in hands and libraries.
pub(crate) static SPELL_A: CardDef = CardDef {
    name: "Test Spell A",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: UNPAYABLE,
        types: Types::SORCERY,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

pub(crate) static SPELL_B: CardDef = CardDef {
    name: "Test Spell B",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        cost: UNPAYABLE,
        types: Types::INSTANT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

pub(crate) static CARDS: CardTable = CardTable::new(&[&LAND, &DUAL, &LEGEND, &SPELL_A, &SPELL_B]);

pub(crate) const LANDS: &Decklist = &[(40, "Test Land")];
pub(crate) const MIXED: &Decklist = &[(20, "Test Land"), (20, "Test Spell A")];

pub(crate) fn table(decks: [&Decklist; 2]) -> GameTable {
    GameTable::new(Format::CONSTRUCTED, &CARDS, decks).unwrap()
}

pub(crate) fn fingerprint(s: &State) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// Plays the first option of every decision but priority, where it plays a land if it can:
/// the starting player plays first, and everyone keeps.
pub(crate) fn land_go(_obs: Observation<'_>, d: &Decision) -> Choice {
    match d.kind {
        DecisionKind::Priority => Choice((d.len() - 1) as u16),
        _ => Choice(0),
    }
}

/// Plays a game to the end, calling `watch` before every decision.
pub(crate) fn play(
    t: &GameTable,
    s: &mut State,
    mut agent: impl FnMut(Observation<'_>, &Decision) -> Choice,
    mut watch: impl FnMut(&State, &Decision),
) -> Outcome {
    let mut x = Scratch::new();
    loop {
        match next(s, t, &mut x, &mut Replay) {
            Step::Over(outcome) => return outcome,
            Step::Decide(d) => {
                watch(s, &d);
                let c = agent(Observation::new(s, d.player), &d);
                apply(s, t, &mut x, &mut Replay, c);
            }
        }
    }
}

/// Advances to the next decision, which must exist.
pub(crate) fn decide(t: &GameTable, s: &mut State) -> Decision {
    let mut x = Scratch::new();
    match next(s, t, &mut x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?} {:?}", x.capacity_stall()),
    }
}

/// Plays first and keeps, returning the first priority decision of the game.
pub(crate) fn begin(t: &GameTable, s: &mut State) -> Decision {
    loop {
        let d = decide(t, s);
        match d.kind {
            DecisionKind::PlayOrDraw => {
                assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Play));
                apply(s, t, &mut Scratch::new(), &mut Replay, Choice(0));
            }
            DecisionKind::KeepOrMulligan => {
                apply(s, t, &mut Scratch::new(), &mut Replay, Choice(0));
            }
            _ => return d,
        }
    }
}

/// The other seat of a table of two. A test at a table of two names it this way; rules code
/// asks the state for `opponents_of` or `next_player`.
trait Other {
    fn other(self) -> crate::facade::ids::Seat;
}

impl Other for crate::facade::ids::Seat {
    fn other(self) -> crate::facade::ids::Seat {
        match self {
            crate::facade::ids::Seat::P0 => crate::facade::ids::Seat::P1,
            crate::facade::ids::Seat::P1 => crate::facade::ids::Seat::P0,
            crate::facade::ids::Seat::P2
            | crate::facade::ids::Seat::P3
            | crate::facade::ids::Seat::P4
            | crate::facade::ids::Seat::P5 => panic!("two-player only"),
        }
    }
}
