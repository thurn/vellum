//! Vellum's kernel: the game state and the only code that writes it.
//!
//! Implements: none. Documents the kernel contract.
//! The kernel owns [`State`] and its storage [`Layout`]s, the slots and references that name
//! objects, the bitboards and fixed queues it is built from, the per-game card table, the
//! zone-move and chance chokepoints, the invariants, and the records, decisions and events
//! that pass between it and the rules. It depends on `vellum_card` alone and holds no rule of
//! the game's flow: turns, priority, casting, mana, combat, layers, triggers and the
//! interpreter are `vellum_rules`'s, which reaches the state through the API below.
//! Kernel modules group stored state and declare rules their operations enforce.
//! [`Layout`] names no rules type: what the rules keep once per layout they read through
//! [`layout::PerLayout`].
//!
//! # The contract
//!
//! Only the kernel writes a field. This text describes the kernel as it is built; a change
//! that makes part of it untrue amends it in the same commit. Every field of [`State`] is
//! private; the sets, queries and player API below exist only where a link names them.
//!
//! ## Mutators
//!
//! A mutator is a method of [`State`], `#[inline]` and generic over the layout: one for each thing
//! the rules do to the state. It takes what the rules decided and makes the whole change, so no
//! caller repeats a part of it. No `&mut` to an object, a player or a queue leaves the crate. One
//! that runs out of a capacity returns [`fixed::Full`], which the rules turn into a stall: the
//! state is then abandoned for its wider copy, so a mutator never undoes.
//!
//! The object mutators are built ([`mutate`]): [`State`]'s way to an object to write is
//! private to the crate. An attachment or a base controller changes only as a permanent
//! enters or a spell is cast, so each is part of that mutator.
//!
//! The zones, the battlefield order, each player's knowledge and the derived cache are the
//! crate's too ([`zone`], [`derive::Rederive`]). Only a mutator marks the cache stale, and only
//! [`State::rederive`] clears the mark, so no rules code holds the flag. Besides the
//! battlefield's own changes, the static abilities on the battlefield may read what no layer
//! writes, as a characteristic-defining ability reads the graveyards: each face declares such
//! inputs ([`static_ability::Inputs`]), the recompute stores those of the permanents, and the
//! zone move marks the cache stale for a graveyard only while one is in that set. The counter
//! mutators take whether the layers read the counters as an argument, which
//! [`State::layers_read_counters`] answers from the same set. A zone is named by a
//! [`state::ZoneKey`], whose rustdoc says how a command zone would join it. In the shared-deck
//! format ([`format::Format::shared_deck()`]) the players share one library and one graveyard,
//! and `ZoneKey` gets no variant for them: each player's bitboard of a shared zone holds the
//! same cards, so `ZoneKey::Of(player, Zone::Library)` names the shared library for either
//! player. [`State::shares_zones`] says whether a game's zones are shared,
//! [`State::zone_owners`] gives the seats whose zones of a kind are distinct, and
//! [`State::holds`] asks whether a card is in one of a player's zones, which a card in a
//! shared zone is for every player. A card in a shared zone has no owner
//! ([`State::has_owner`]). Both layouts keep the libraries and the graveyards in a
//! [`layout::Piles`], whose list for a player is `player & mask`, the mask a byte of
//! [`state::Zones`] set at the deal: 1 when each player has their own, 0 when they share one.
//! A read of a library or graveyard is the same in both formats, and the zone move tests the
//! mask once and keeps what only a shared game does out of line.
//!
//! The players, the turn, the random streams, the profile, the budgets and the outcome are
//! private as well, with a mutator for each thing the rules do to them. The kernel moves the
//! turn as it is told and holds none of its rules: which step follows which, and when a
//! budget stalls the game, are the rules' to say. The random streams are drawn only inside
//! the chance chokepoints ([`zone`], [`chance`]); [`State::reseed`] and
//! [`State::set_profile`] are the two game-level writes a search or a session makes.
//!
//! | The rules | Mutators | What each leaves consistent |
//! | --- | --- | --- |
//! | move an object between zones (see CR 400.7), draw, order or shuffle a library, end a token | [`State::move_object`], [`State::draw`], [`State::reorder_library`], [`State::shuffle_library`], [`State::rebind_at_random`], [`State::cease_to_exist`] | the new incarnation and its reset fields; both zones' membership bitboards; the ordered library, graveyard and stack; the battlefield queue and every permanent's index into it; `derived_dirty`, for a graveyard while a permanent reads the graveyards; the attachments, combat references and exile links that named it; what the stores held about it, which ends ("Stores"); its identity, settled before anyone sees it ([`chance`]); both players' knowledge |
//! | give a card in a shared library or graveyard to the player who takes it out, or take it back from a move that did not happen | [`State::claim`], [`State::disown`] | its owner and base controller change together; a card that enters a shared zone has them reset to no owner and a base controller of [`Seat::P0`] by the zone move, after what reads its old owner |
//! | change a permanent's status, damage or counters | [`State::set_tapped`], [`State::set_summoning_sick`], [`State::reset_permanents_for_turn`], [`State::note_control_changes`], [`State::turn_face_up`], [`State::turn_face_down`], [`State::transform_permanent`], [`State::flip_permanent`], [`State::mark_damage`], [`State::clear_damage`], [`State::clear_damage_except`], [`State::add_counters`], [`State::remove_counters`], [`State::order_timestamps`] | a face with its timestamp and who knows it; permanents reordered keep the timestamps they had among them; `derived_dirty` where the kernel can tell the layers read the field |
//! | phase permanents out and in (see CR 702.26) | [`State::phase_out`], [`State::phase_in`] ([`phasing`]) | the zone, incarnation and stores untouched; the battlefield queue, the owner's battlefield bitboard and the set of phased-out permanents; what is attached phases with its permanent, and what phased out alone phases in unattached once its permanent left; combat references to it end; who it phases in for, where that is not its base controller ([`memos::Memo::PhasedOutUnder`]); `derived_dirty` |
//! | put a spell on the stack, make a token, have a permanent enter, merge a mutating spell with a permanent (see CR 731), put a meld card under the permanent its partner melded into (see CR 713.6) | [`State::become_spell`], [`State::make_token`], [`State::arrive`] with a [`mutate::Arrival`], [`State::remember`], [`State::merge`], [`State::meld_under`] | what a permanent enters with (tapped, attacking, its face, controller, counters and what it is attached to) is set as one change, before anything reads it; a merged permanent stays the object it was, its other cards in [`vellum_card::Zone::Merged`] with a [`memos::Memo::PartOf`], its values a copy effect's: the top card's face and every ability of each other card ([`copiable::additions::Addition::every_ability`]); its cards leave with it ([`State::move_object`], see CR 731.3) |
//! | declare and end combat | [`State::declare_attacker`], [`State::choose_attacked`], [`State::declare_blocker`], [`State::block`], [`State::mark_struck_first`], [`State::remove_from_combat`], [`State::end_combat`] | the combat flags and the combat reference change together; nothing stays related to a permanent removed from combat |
//! | show or hide a card | [`State::reveal`], [`State::look`], [`State::forget`], and for a paused resolution [`State::keep_seen`] | each player's knowledge; the identity is settled first |
//! | store the layers' results | [`State::rederive`], which lends the cache to the one function that fills it ([`derive::Rederive`]) | the derived table by battlefield index, the listening and replacing masks, the rules the static abilities change for each player, the layer inputs the static abilities read ([`static_ability::Inputs`]), whether an effect removed abilities (for [`State::has_ability`]) or changed land types (for [`State::makes_card_mana`] and [`State::intrinsic_mana`]), whether any permanent is face down (for [`State::any_face_down`]), what each face-down permanent's controller sees, `derived_dirty` cleared |
//! | change a player | [`State::gain_life`], [`State::lose_life`], [`State::damage_player`], [`State::add_mana`], [`State::spend_mana`], [`State::add_remembered_mana`], [`State::spend_remembered_mana`], [`State::empty_mana_pools`], [`State::count_land_played`], [`State::declare_mulligan`], [`State::keep_hand`], [`State::count_bottomed`], [`State::count_mulligan`], [`State::add_emblem`] | a pool spends only mana it holds, and holds at most five entries of mana that remembers or is kept until end of combat in [`Small`] (a sixth is `Full`); a hand is kept with what it owes the bottom of the library; a mulligan taken is one to declare again |
//! | move the turn, count toward a budget, end or restart the game | [`State::set_starting_player`], [`State::begin_turn`], [`State::begin_step`], [`State::give_priority`], [`State::pass_priority`], [`State::reset_passes`], [`State::declare_attack`], [`State::begin_blockers_step`], [`State::set_cleanup_check`], [`State::count_decision`], [`State::count_state_based_check`], [`State::state_based_checks`], [`State::reset_state_based_checks`], [`State::end_game`], [`State::restart`] | passes reset with priority; the lands played and the decisions offered begin again with the turn; that attackers were declared ends with the combat ([`State::end_combat`]), while tracked attackers are remembered for the turn |
//! | use the stack | [`State::put_on_stack`], [`State::take_top_of_stack`], [`State::take_off_stack`] and [`State::take_ability_off_stack`], which return the entry, [`State::announce_x`], [`State::announce_target`], [`State::record_spent_on_x`] | a spell's entry goes on once its card is in the stack zone and comes off before the card leaves, so the zone move keeps the stack's set of objects and these keep its order; an entry taken off repairs the other entries' ability targets, which name abilities by their place ([`state::Target`]); a spell's entry taken off without resolving is kept when an ability still on the stack or waiting to be put there needs the departed spell's characteristics ([`State::departed_spell`]); the mana spent on an ability's X is kept only in `Large`, and recording it in `Small` is `Full` ([`state::SpentMana`]) |
//! | note who passes on the same trigger again unasked (architecture §15) | [`State::note_yield`], [`State::note_resolving`] | putting anything on the stack forgets both, so a player who passed on a trigger is asked about whatever joins the stack |
//! | queue triggers | [`State::queue_trigger`], [`State::take_trigger`], [`State::delay_trigger`], [`State::delay_trigger_on_departed`], [`State::fire_delayed`] | a delayed trigger that fires waits with the others, once. A reflexive trigger (see CR 603.12) is queued at once as the instruction that makes it runs, and is named as a delayed one is: its `TriggeredAbility` is its own ability's index on its face, whose trigger is `Trigger::REFLEXIVE` |
//! | note that the state triggers were matched (see CR 603.8) | [`State::set_states_due`] | whether they are due again: storing the layer results ([`derive::Rederive::finish`]) makes them due |
//! | begin or end the noncombat damage that several sources deal at once (see CR 603.2c) | [`State::set_dealing_at_once`] | [`State::deals_at_once`], false between decisions |
//! | keep and forget last-known information (see CR 603.10a) | [`State::record_last_known`], [`State::remember_host`], [`State::forget_last_known`] | one row for each object that left, copied from its current layer results before it moves; a row no waiting trigger, stack entry or delayed trigger names is forgotten |
//! | open and settle a question | [`State::ask`], [`State::settle_question`], [`State::pause_resolution`], [`State::resume_resolution`], [`State::record_answer`] | a question is open or priority is; a paused resolution keeps what each player knew as it began, and only resuming it gives that back |
//! | start and end what a card creates | [`State::start_effect`], [`State::start_effects`], [`State::start_effect_on_set`], [`State::expire`] | an effect's timestamp; the kinds live in its store; the slots a store has entries about; a locked-in set's place in the store's table; `derived_dirty` where the entry is a layer input |
//!
//! ## Events
//!
//! A mutator whose change a player can see returns the [`event::Event`] it caused, marked
//! `#[must_use]`. It neither pushes to the [`event::Sink`] nor runs anything after. The
//! rules' pipeline (`vellum_engine`'s `event::settle`) takes every such event: it refreshes
//! the layers, matches triggers and records the event. Three reasons:
//!
//! - What follows an event is rules the kernel cannot call, and it must happen with the
//!   event in hand before anything else reads the state.
//! - Search runs with the sink off and still matches triggers on the event, so the sink
//!   cannot carry it. A returned value inlines to what the pipeline builds today.
//! - The kernel knows what changed; only the rules know why. `settle` adds the cause as it
//!   records, so no mutator takes one and no event exists without its change.
//!
//! The checks deny warnings (clippy with `-D warnings`), so dropping an event does not pass
//! them: no visible change happens without one. A mutator takes as an argument what the event needs and the state cannot say,
//! such as a zone change's [`event::Reason`] or the source of damage. Bookkeeping no player
//! sees as an event (passes, budgets, the open question, the derived cache) returns nothing,
//! and neither does a change the rules announce as part of a larger one: what a permanent
//! enters with is part of its zone change, and each pick of a combat declaration is part of
//! the declaration, announced once it is whole (see CR 508.1, 509.1): [`State::declare_attack`]
//! returns that event. Spending mana and the steps of a mulligan are no event today.
//! [`State::end_game`] returns none either: the rules announce a win or a loss to each
//! player with its cause, and a stall, which is no rules outcome, to no one. It may replace
//! an outcome already there, because a state that ran out of a capacity is abandoned. The
//! zone move itself returns nothing: its event carries the reason the pipeline moved it for,
//! and the deal and a mulligan move cards before the game's first turn with no event at all
//! (see CR 103.5).
//!
//! ## Entities and records
//!
//! [`State`], [`state::Object`], [`state::Player`], [`state::Turn`] and [`state::Zones`] have
//! kernel-owned fields, read through getters and written by mutators. Definition indices and
//! base controllers are read through queries. Rules code builds records such as
//! [`state::StackEntry`], [`state::PendingTrigger`], [`state::Target`] and [`state::Casting`].
//! [`state::Derived`] carries layer results into the kernel. [`State::decider`] sets a
//! [`decision::Decision`]'s answerer for player control (see CR 724). [`state::Resolving`] holds the
//! kernel's record of what each player knew at the start of the resolution. [`vellum_card::SpecIx`],
//! [`vellum_card::AbilityIx`] and [`vellum_card::GrantIx`] identify entries in separate lists.
//!
//! ### Object references
//!
//! A [`state::ObjectRef`] holds a slot and its incarnation. Zone moves, library rebinds and
//! returning a token slot to the pool increment it. The increment past 65,535 returns
//! [`fixed::Full`] in both layouts, so the 65,536th change stalls the game with earlier
//! references still stale.
//!
//! Rules actions take [`reference::Permanent`] for battlefield actions, [`reference::Spell`]
//! for spell objects and [`reference::CardIn`] or [`reference::Cards`] for cards in one zone.
//! Ability entries use stack places. At an old caller use
//! `let Some(permanent) = s.permanent(raw) else { return Ok(()); };`. Decisions and open
//! questions keep bare slots, which name objects only in the state that asked ([`decision::Opt`]).
//! Check [`State::current`] immediately before mutating through a stored reference. Phasing
//! keeps the same incarnation, so validate a stored battlefield reference with
//! [`State::permanent`] before use. For a slot from the current battlefield or a new arrival,
//! [`State::permanent_at`] gets the current reference.
//! [`State::phasing_in_for`] selects phased-out permanents for [`State::phase_in`].
//! [`reference::Permanents`] and [`reference::Cards`] select slots for one instruction.
//! Use `.slots()` for batch events and unconverted calls. For sequential actions on permanents
//! use [`State::next_permanent`] to read them in battlefield order.
//!
//! A memo naming an object that can leave while the memo lasts holds a [`memos::Link`] (slot and
//! incarnation byte). A bare slot is kept only where its object cannot change while the memo lasts:
//! a [`memos::Memo::PartOf`] component leaves with its merged permanent; each way a
//! [`memos::Memo::Prepared`] copy leaves exile uncast sets it to `None`
//! (`State::detach_prepare_copy`), and casting it ends the memo (see CR 723.3c); a
//! [`memos::Memo::CombatBand`] number is only compared between memos, and bands are declared while
//! nothing moves and end with combat (see CR 702.22e). Zone departure clears attachments and combat
//! references to that slot, including [`state::AttackTarget::Planeswalker`].
//! [`effects::Affects::Object`] stores both the slot and incarnation, exposed together as an
//! [`state::ObjectRef`].
//!
//! ## The board door
//!
//! [`State::board`] lends a [`board::Board`], the one handle that arranges a position with no
//! event and no rules action: `place`, `place_token`, the `set_*` methods, `attach`,
//! `swap_cards`, `add_emblem`, `order_library`, `begin_at`, `begin_before_turn`,
//! `set_flip_winner`, `renumber_deck_slots` and `reverse_deck_slots`, and `corrupt`, which
//! breaks a state for the tests of the invariant check. Scenarios, checkpoints, tools and
//! tests go through it. A card body is lent the state shared, so it cannot open the door,
//! and rules code has no use for it: the `board-door` check in the `names` lane refuses
//! `.board()` and `board::Board` in `vellum_engine` and `vellum_cards` outside their tests.
//!
//! ## Stores
//!
//! A struct field holds what the Comprehensive Rules give a player, an object or the turn.
//! What a card creates lives in a store. **Effects** holds continuous effects from resolved
//! spells and abilities. **Memos** holds how an object was cast or entered, its Class level
//! and whether it was solved. **Trackers** holds what happened this turn that a card reads.
//! [`State::signature`] compares a slot's entries in these stores and [`counters`].
//!
//! ### What each store holds
//!
//! | What a card creates | Where it lives |
//! | --- | --- |
//! | a replacement of zone changes or counters until a time ("if a card would be put into your graveyard from anywhere this turn, exile it instead", "until end of turn, if you would put one or more +1/+1 counters on a creature you control, put that many plus one") | Effects: an entry on the player who controlled the spell or ability, payload [`effects::Payload::Replacing`], which names the instruction by card, ability and place, or [`effects::Payload::ReplacingAbout`] with a permanent as well ("they enter as copies of the chosen creature"). Every move and every counter put applies it (the rules' `replacement::moving` and `replacement::counters`) |
//! | a layer change on an object | Effects: an entry on the object, payload [`effects::Payload::Layer`] of a [`effects::LayerChange`] |
//! | an object put somewhere else instead of a graveyard | Effects: an entry on the object, payload [`effects::Payload::Move`] |
//! | a rule change for a player for a while ("you may cast sorceries as though they had flash" until their next turn) | Effects: an entry on the player, payload [`effects::Payload::Rule`], or [`effects::Payload::RuleBy`] with the amount read as the effect began ("cost {X} less to cast, where X is the amount of life you lost this turn"). A game numbers the rule changes its cards name ([`rule_changes::Rules`]); a static ability's rule changes for players are found with the layers ("Static rule changes") |
//! | a combat requirement or restriction about a creature for a while ("target creature must be blocked this turn if able") | Effects: an entry on the creature, payload [`effects::Payload::Rule`] ("Static rule changes") |
//! | a step or phase a player skips the next time ("that player skips their next untap step"), permanents that stay tapped through a player's next untap step or return to their owners' hands in it, or what a creature does the next time it adapts | Effects: an entry on the player or the creature, payload [`effects::Payload::OneTime`], ended as it is used by [`State::skip_next`], [`State::use_up_kept_tapped`], [`State::take_returning_as_untaps`] or [`State::adapts_as_bare`] |
//! | a rule change for one phase an effect added ("Only land creatures can attack during that combat phase.") | Effects: an entry on the player whose spell or ability added the phase, payload [`effects::Payload::InPhase`] of the rule's number and the number of the phase's first step in the turn's plan. In force once that step has been taken ([`State::phase_rules`]) and ended with the phase ([`State::end_phase_rules`]) |
//! | mana of any type may be spent to cast a spell | Effects: an [`effects::Payload::Cost`] of [`effects::CostChange::AnyType`] on the spell, started as it is cast ([`State::paid_with_any_type`]) |
//! | colorless mana may be spent as though it were mana of any color to cast a spell | Effects: an [`effects::Payload::Cost`] of [`effects::CostChange::ColorlessAnyColor`] on the spell, started as it is cast ([`State::paid_with_colorless`]) |
//! | mana from snow sources may be spent as though it were mana of any color to cast a spell | Effects: an [`effects::Payload::Cost`] of [`effects::CostChange::SnowAnyColor`] on the spell, started as it is cast ([`State::paid_with_snow_as_any_color`]) |
//! | mana may be spent as though it were mana of any color to cast a spell | Effects: an [`effects::Payload::Cost`] of [`effects::CostChange::AnyColor`] on the spell, started as it is cast ([`State::paid_with_any_color`]) |
//! | generic mana a spell cast from exile costs less ("Spells you cast this way cost {2} less to cast.") | Effects: an [`effects::Payload::Cost`] of [`effects::CostChange::Decrease`] on the spell, started as it is cast ([`State::cost_decrease`]) |
//! | the affinity a spell has for the permission it was cast under ("If you do, it has affinity for artifacts.") | Effects: an [`effects::Payload::Cost`] of [`effects::CostChange::Affinity`] on the spell, started as it is cast ([`State::affinity_given_by`]) |
//! | counters of its caster paid for a spell rather than its mana cost | Effects: an [`effects::Payload::Cost`] of [`effects::CostChange::PaysCounters`] on the spell, started as it is cast ([`State::counters_for_cost`]) |
//! | values of X that the offer a spell was cast under allows | Effects: an [`effects::Payload::Cost`] of [`effects::CostChange::OfferedX`] on the spell for each, started as it is cast ([`State::offer_allows_x`]) |
//! | how many spells that a rule change's filter accepts each player cast this turn ("the first creature spell with flying you cast during each of your turns") | Trackers: a count at a place the table gives the rule change ([`trackers::Tallies::matching`]), noted with [`State::count_matching`] and read with [`State::matching_cast`] |
//! | how many spells that a trigger's or a tally's filter accepts each player cast this turn ("your first Human creature spell each turn", "the number of noncreature spells they've cast this turn") | Trackers: a count at a place the table gives the filter, noted with [`State::count_cast_filters`] and read with [`State::casts_matching`] |
//! | how many spells each player cast, and how many nontoken permanents they put onto the battlefield, during their own last turn ("unless that player cast a spell or put a nontoken permanent onto the battlefield during their last turn") | Trackers: a count of this turn and one that keeps it as that player's turn ends ([`trackers::Count`]'s `SpellsCastOwnTurn` and `NontokensPutOwnTurn`), read with [`State::tallied`], only in a game with a card that asks |
//! | how many permanents that a tally's filter accepts entered under each player's control this turn ("the number of Mounts and/or Vehicles that entered the battlefield under your control this turn") | Trackers: a count at a place the table gives the filter, noted with [`State::count_at`] and read with [`State::entered_matching`] |
//! | how many objects that a tally's filter accepts moved from one zone to another this turn, for the player who controlled each or whose zone it was put into ("three or more creature cards were put into graveyards from anywhere this turn", "the number of Zubera that died this turn") | Trackers: a count at a place the table gives that kind of move, noted with [`State::count_at`] and read with [`State::moves_matching`] |
//! | the total power of the creatures that a tally's filter accepts that died under each player's control this turn ("the total power of Daleks that died this turn") | Trackers: two sums at places the table gives the filter, of the powers above zero and of those below, noted with [`State::count_at`] and read with [`State::power_died`] |
//! | how many cards that a trigger's filter accepts each player discarded this turn ("you discard one or more nonland cards for the first time each turn") | Trackers: a count at a place the table gives the filter, noted with [`State::count_discarded`] and read with [`State::first_discards_of`] |
//! | how many tokens that a tally's filter accepts each player created this turn ("the number of Treasure tokens you created this turn") | Trackers: a count at a place the table gives the filter, noted with [`State::count_at`] and read with [`State::created_matching`] |
//! | which kinds of permanent made the mana spent so far on the spell or ability a player is paying for ("if mana from a Treasure was spent to cast it or activate it") | Trackers: a set at one place, noted with [`State::note_payment_marks`] and taken with [`State::take_payment_marks`] as the payment is complete |
//! | how many permanents that a tally's filter accepts each player sacrificed this turn ("if you sacrificed three or more Clues this turn") | Trackers: a count at a place the table gives the filter, noted with [`State::count_at`] and read with [`State::sacrificed_matching`] |
//! | the greatest mana value among the spells that a tally's filter accepts that each player cast this turn ("the greatest mana value among instant and sorcery spells you've cast this turn") | Trackers: a value at a place the table gives the filter, noted with [`State::note_greatest_cast`] and read with [`State::greatest_cast`] |
//! | how many counters of a kind were removed this turn from permanents each player controlled ("an oil counter was removed from a permanent you controlled this turn") | Trackers: a count at a place the table gives the kind of counter, noted with [`State::count_at`] and read with [`State::counters_removed`] |
//! | which objects dealt damage this turn, and who controlled them ("three or more sources you controlled dealt damage this turn", "a creature that dealt damage this turn") | Effects: an entry on the player who controlled the source, payload [`effects::Payload::DamageSource`] of the source as it was, noted with [`State::note_damage_source`] and read with [`State::was_damage_source`]. It outlives the source and ends as the next turn begins. How many each player had is a count of the Trackers |
//! | how much damage an object has dealt each player this turn ("if it has dealt 10 or more damage to that player this turn", "creature that dealt damage to you this turn"), and which did as creatures ("dealt damage by two or more creatures this turn") | Effects: an entry on the player who was dealt it, payload [`effects::Payload::DamageToPlayer`] of the source as it was, noted with [`State::note_damage_to_player`] and read with [`State::damage_dealt_to`]. It outlives the source and ends as the next turn begins |
//! | how much damage an object has dealt this turn, to all recipients ("if it has dealt 3 or more damage this turn"), or while a player controlled it ("if a source you controlled dealt 5 or more damage this turn") | Effects: an entry on the game or on that player, payload [`effects::Payload::DamageBy`] of the source as it was, noted with [`State::note_damage_by`] or [`State::note_controlled_damage`] and read with [`State::damage_dealt_by`] or [`State::one_source_dealt`], only in a game with a card that asks. It outlives the source and ends as the next turn begins |
//! | which names the spells cast this turn had ("a spell that was cast this turn") | Effects: an entry on the caster for each name, payload [`effects::Payload::SpellCast`] of a spell's copiable values as it was cast, noted with [`State::note_spell_names`] and read with [`State::shares_name_with_cast`], only in a game with a card that asks. It outlives the spell and ends as the next turn begins |
//! | additional counters a spell's permanent enters with ("that creature enters with an additional +1/+1 counter on it") | Effects: an entry on the spell, payload [`effects::Payload::EntersWith`], read as it enters with [`State::entry_counters`]. It ends with the spell |
//! | a permission to cast a card, for a turn or for as long as it stays in its zone | Effects: an entry on the card, payload [`effects::Payload::Cast`] of an [`effects::Permission`] naming the player and the terms the spell is cast on; "this turn" is [`store::Duration::EndOfTurn`], and either way it ends with the card's object. [`State::cast_permissions`] reads them |
//! | an extra cost a permission's terms add | Effects: an [`effects::Payload::Cost`] on the spell, started as it is cast from the permission's terms. Before the cast the cost is read of the permission; from then on of the cost changes on the spell ([`State::cost_increase`]) |
//! | a spell exiled as it leaves the stack because of how it was cast, or cast with flashback | the permission's terms carry it to the cast, which starts an [`effects::Payload::Move`] on the spell: exile instead of a graveyard, or [`effects::MoveReplacement::Flashback`], exile instead of anywhere else (see CR 702.34a). Every move of the spell applies it where it applies any replacement (the rules' `replacement::moving`), and "was a flashback cost paid" is whether that replacement is on the spell |
//! | the one object that a resolving instant or sorcery targets | Memos: one [`memos::Memo::SoleTarget`] on the spell, only in a game with a card that asks ([`State::is_sole_target`]) |
//! | which permanents were tapped this turn to pay for an object's activated abilities | Memos: one [`memos::Memo::TappedToPayFor`] on the permanent for each such object, only in a game with a card that asks |
//! | whether a creature blocked or became blocked since a player's last upkeep | Memos: one [`memos::Memo::InBlockSinceUpkeep`] on it of the players since whose upkeep it did, only in a game with a card that asks ([`State::in_block_since_upkeep`]) |
//! | which creatures crewed or saddled a permanent this turn | Memos: one [`memos::Memo::Mounted`] on the creature for each permanent it was tapped for, one [`memos::Memo::Crewed`] for each it was tapped to crew, and one [`memos::Memo::CrewedBy`] on a Vehicle for each creature ([`State::crewers`]), kept in [`state::LastKnown::helped`] once the Vehicle has left. What kinds of creature crewed a Vehicle: one [`memos::Memo::CrewedByKinds`] on it, kept in [`state::LastKnown::crewer_kinds`] |
//! | what kinds of object damaged a permanent this turn or were in a declared block with it ("dealt damage this turn by a Spider you controlled") | Memos: one [`memos::Memo::Met`] on it for each kind, only in a game with a card that asks ([`State::note_met`]) |
//! | how many different sources of a kind dealt a player combat damage this turn ("dealt combat damage by three or more Pirates this turn") | Trackers: a count of the player for each filter ([`State::combat_damagers`]), only in a game with a card that asks. One [`memos::Memo::Met`] on each source keeps it from being counted twice |
//! | how many different creatures of a kind a player attacked with this turn ("you attacked with three or more Merfolk this turn") | Trackers and Memos: the same, a count of the player for each filter ([`State::attacked_with_at_least`]) and a [`memos::Memo::Met`] on each creature |
//! | which kinds of permanent a player put a counter on this turn ("you put a counter on a creature this turn") | Trackers: one bit of the player for each filter ([`State::put_counter_on_kind`]), only in a game with a card that asks |
//! | which player a permanent entered the battlefield under the control of this turn, whoever controls it now | Memos: a [`memos::Memo::Met`] on it too, only in a game with a card that asks |
//! | which players put a counter, or a +1/+1 counter, on a permanent this turn, and whether it became tapped this turn | Memos: a [`memos::Memo::Met`] on it for each, only in a game with a card that asks ([`State::note_counter_put`], [`State::note_tapped`]) |
//! | how many times a permanent attacked this turn, and which players ("for each time it has attacked this turn", "each player this creature attacked this turn") | Memos: one [`memos::Memo::Attacks`] on it, only in a game with a card that asks ([`State::attacks_this_turn`], [`State::players_attacked`]). The players are kept in [`state::LastKnown::players_attacked`] once it has left |
//! | whom a permanent attacked during a player's last combat ("that this creature didn't attack during your last combat") | Memos: one [`memos::Memo::RecentAttacks`] on it for each player it attacked for, only in a game with a card that asks ([`State::attacked_last_combat`]) |
//! | whether an attacker enlisted a creature this combat ("if it enlisted a creature this combat") | Effects: an entry on the player who controlled the attacker, payload [`effects::Payload::TurnFact`] of the attacker as it was, noted with [`State::note_enlisted`] and read with [`State::enlisted_this_combat`], only in a game with a card that asks. It outlives the attacker and ends with the combat phase |
//! | which creatures a creature blocked this turn, and who controlled each then ("all creatures that were blocked by target Wall this turn") | Effects: an entry on the blocker for each attacker, payload [`effects::Payload::TurnFact`], noted with [`State::note_blocked`] and read with [`State::blocked_this_turn_by`] and [`State::controller_when_blocked`], only in a game with a card that asks. It outlives the attacker and ends with the blocker or the turn |
//! | which creatures could have attacked this turn ("except for creatures that couldn't attack") | Effects: an entry on the player who controlled the creature, payload [`effects::Payload::TurnFact`] of the creature as it was, noted with [`State::note_could_attack`] and read with [`State::could_have_attacked`], only in a game with a card that asks |
//! | whether a permanent turned face up this turn ("a creature you control that was turned face up this turn") | Effects: an entry on the player who controlled it, payload [`effects::Payload::TurnFact`] of the permanent as it was, noted with [`State::note_turned_up`] and read with [`State::turned_up_this_turn`], only in a game with a card that asks. It outlives the permanent and ends as the next turn begins |
//! | how many times a permanent regenerated this turn, which creatures became blocked this turn, and which permanents dealt a permanent damage this turn | Effects: entries with a payload [`effects::Payload::TurnFact`] of the object as it was, each only in a game with a card that asks ([`State::times_regenerated`], [`State::was_blocked_this_turn`], [`State::damagers_of`]). They end as the next turn begins |
//! | who controlled the last spell of a kind that dealt a player damage this turn ("the last red instant or sorcery spell that dealt damage to you this turn") | Effects: an entry on that player for each kind, payload [`effects::Payload::TurnFact`], noted with [`State::note_spell_damage`] and read with [`State::last_spell_to_damage`], only in a game with a card that asks |
//! | whom a permanent has dealt damage to this game ("each opponent and planeswalker it has dealt damage to this game") | Memos: one [`memos::Memo::DamagedPlayers`] on it ([`State::players_damaged_this_game`]), and one [`memos::Memo::DamagedThisGameBy`] on each planeswalker naming it, only in a game with a card that asks |
//! | which permanents an object phased out ("a creature that hasn't been phased out with this Attraction"), and whose roll a phased-out one waits for | Memos: one [`memos::Memo::PhasedOutWith`] on it naming the object, only in a game with a card that asks ([`State::note_phased_out_with`]), and one [`memos::Memo::PhasedOutUntilRoll`] until it phases in ([`State::phased_out_until_roll`]) |
//! | whether a permanent attacked during a player's last turn ("if it attacked during your last turn") | Memos: one [`memos::Memo::TurnsAttacked`] on it for each player it attacked for, only in a game with a card that asks ([`State::attacked_last_turn_of`]) |
//! | whether a creature blocked this turn, or a card was put into its graveyard this combat | Memos: one [`memos::Memo::BlockedThisTurn`] or [`memos::Memo::PutIntoGraveyardThisCombat`] on it, only in a game with a card that asks ([`State::blocked_this_turn`], [`State::put_into_graveyard_this_combat`]) |
//! | whether a permanent entered since a player's last turn ended ("creature that entered since your last turn ended") | Memos: one [`memos::Memo::EnteredSinceTurnOf`] on it of the players who have ended no turn since, only in a game with a card that asks ([`State::entered_since_turn_of`]) |
//! | the "left" or "right" pile a creature is in for this combat, or the one an attacker can be blocked from | Memos: one [`memos::Memo::LeftRight`] on it for each division, only in a game with a card that divides creatures so |
//! | the sector a creature was assigned to while a permanent has space sculptor | Memos: one [`memos::Memo::Sector`] on it, only in a game with a card that has space sculptor ([`State::sector_of`]) |
//! | which permanents with the supertype world got it first, and which at the same time | Memos: one [`memos::Memo::WorldRank`] on each, only in a game with a world card ([`State::rank_worlds`], [`State::newest_worlds`]) |
//! | whether a creature attacked a battle this turn | Memos: one [`memos::Memo::AttackedBattle`] on it, only in a game with a card that asks ([`State::note_attacked_battle`]) |
//! | whether a permanent has dealt combat damage since it entered ("as long as they haven't dealt combat damage yet") | Memos: one [`memos::Memo::DealtCombatDamage`] on it, only in a game with a card that asks ([`State::has_dealt_combat_damage`]) |
//! | whether a permanent dealt combat damage to a creature this turn | Memos: one [`memos::Memo::CombatDamagedCreature`] on it, only in a game with a card that asks ([`State::combat_damaged_creature`]) |
//! | whether a permanent dealt damage to another creature this turn | Memos: one [`memos::Memo::DamagedAnotherCreature`] on it, only in a game with a card that asks ([`State::damaged_another_creature`]) |
//! | how much damage a permanent was dealt this turn ("the amount of damage dealt to it this turn") | Memos: one [`memos::Memo::DamageTaken`] on it, added to as damage is dealt and only in a game with a card that asks ([`State::damage_taken`]), kept in [`state::LastKnown::damage_taken`] once it has left |
//! | how many times a permanent has mutated | Memos: one [`memos::Memo::Mutated`] on it, added to as a spell merges with it ([`State::times_mutated`]), kept in [`state::LastKnown::helped`] once it has left |
//! | how often a player cycled a card of one name this game | Trackers: a few bits for each player and each card that asks, only in a game with one ([`State::times_cycled`]) |
//! | how often a player cast a spell of one name this game | Trackers: two bits for each player and each card that asks, beside the cycles above, only in a game with one ([`State::named_casts`]) |
//! | whether a creature of one name dealt a player combat damage this game | Trackers: one bit for each player and each name a card gives, beside the casts above, only in a game with one ([`State::combat_victim`]) |
//! | whether a condition held as a spell was cast ("if you controlled a Mount as you cast this spell") | Memos: one [`memos::Memo::HeldAsCast`] on the spell, a bit for each condition its face asks ([`GameTable::asked_as_cast`]), written as it becomes cast and read with [`State::held_as_cast`]. A permanent whose enters ability asks it ("if you cast it during your main phase") keeps the memo of its spell |
//! | how much something was as a spell was cast ("for each modified creature you controlled as you cast this spell") | Memos: one [`memos::Memo::AmountAsCast`] for each such amount, noted with [`State::remember_amount_as_cast`] and read with [`State::amount_as_cast`] |
//! | how many more loyalty abilities of a permanent each player activated this turn than the rules allow, as an effect lets them | Memos: one [`memos::Memo::LoyaltyExtra`] on it for each, naming the player, only in a game with such an effect ([`State::extra_loyalty_used`]) |
//! | which players' spells and abilities targeted a permanent this turn ("becomes the target of a spell or ability you control for the first time each turn") | Memos: one [`memos::Memo::TargetedBy`] for each player, written with [`State::note_targeted`] once the event's triggers are matched and read with [`State::targeted_by`] |
//! | the X a permanent entered with | Memos: the permanent's `X` ([`memos::Memo::X`]) |
//! | the costs paid as an object was cast (kicked, evoked, impending, offspring) | Memos: [`memos::Memo::Paid`], one entry holding the set of them (`vellum_card::CastingKinds`, two bytes: the first holds the additional costs kicker, the second kicker, offspring and replicate and the code of the one alternative cost, the second holds the later additional costs, such as bargain and gift, and the code of a later alternative cost, such as spectacle or freerunning, and is hashed only when one is set), with a bit in the store's index for each kind of casting option, which later kinds share. A cast trigger's controller keeps the first byte alone |
//! | a status of a permanent that no copy effect copies (doesn't untap during its next untap step, renowned, saddled, suspected, harnessed, had counters put on it this turn, owes its echo cost) | Memos: one [`memos::Memo::Marks`] on the permanent, a bit for each status ([`memos::ObjectMarks`]); a new status joins the memo, written by [`State::mark`] and read by [`State::marks`] |
//! | who is the monarch, who has the initiative, the city's blessing and an enduring story, day or night, each player's speed and place in a dungeon | `PlayerMarks`, eight bytes: one of holders (two bits for each exclusive designation, a bit for each player's blessing), one of the game (two bits of day and night, three of speed for each player) and three for each player's dungeon. It is hashed only when it holds something, and day, night and speed only when one is set, so a game without them hashes as before; nothing is written in a game without [`table::Capability::PlayerMarks`] |
//! | a card exiled with a permanent, or until it leaves | Memos: a memo of the exiled card naming what exiled it by slot and incarnation ([`memos::Memo::ExiledWith`], [`memos::Memo::ExiledUntil`]; "Duration and expiry" says how the first outlives that object), read by [`State::linked`] and [`State::exiled_until`]. One exiled so from a hand has [`memos::ObjectMarks::RETURNS_TO_HAND`] too. A permanent phased out until another leaves has [`memos::Memo::PhasedOutUntil`], and [`State::waiting_for`] finds both |
//! | the creature an Aura put onto the battlefield | Memos: a memo of the creature naming the Aura by slot and incarnation ([`memos::Memo::PutOntoBattlefieldWith`]), which outlives the Aura as [`memos::Memo::ExiledWith`] does, read by [`State::linked`] |
//! | a permanent an ability assimilated, where another ability of its source names it | Memos: a memo of the permanent naming the source by slot and incarnation ([`memos::Memo::AssimilatedWith`]), written only in a game with [`table::Capability::NamesAssimilated`] and read by [`State::linked`] |
//! | the permanent whose ability created a token, where the token's own ability names it, also for a copy of that token | Memos: a memo of the token naming the creator by slot and incarnation ([`memos::Memo::CreatedBy`]), written as the token enters and copied with the X of an X/X token ([`memos::Inherited`]), kept with that X in [`state::LastKnown::inherited`] once the token has left, read by [`State::created_by`] |
//! | the controller a static ability gave a permanent, which the next layer results are compared with | Memos: [`memos::Memo::ControlledBy`], kept only where that controller is not the base controller and only in a game with [`table::Capability::StaticControl`] or an ability that triggers on a control change, written by [`State::note_control_changes`] |
//! | a loyalty ability activated this turn, a permanent that entered this turn | Trackers, keyed by permanent: a kind of [`trackers::Tracker`] each, noted with [`State::track`] and read with [`State::tracked`] |
//! | counters of a kind no object keeps in a field | the counters table ([`counters::CounterTable`]), a row for each kind on each object, beside the three kinds the rules themselves read, which stay fields of the object. The kinds are the vocabulary's list (`vellum_card::counter_kinds`), and [`State::add_counters`], [`State::remove_counters`] and [`State::counters_of`] take any of them |
//! | a token's copiable values with a copy's exceptions | Effects: a copy effect on the token ([`effects::Payload::Copy`]) holding its copiable values with their exceptions ([`copiable::additions::Addition`], see CR 707.9b), behind [`state::Flag::Copy`] so that [`State::copiable`] of any other object is one bit test. The zone move carries a token's copy effect to its next incarnation ([`effects::copy`]). A card under a copy effect, such as one that entered as a copy ([`State::enter_as_copy`]) or became one ([`State::become_copy`]), remembers the card it really is ([`memos::Memo::Really`]), which [`State::card_really_is`] and [`State::definition_name`] read and the zone move makes it again |
//!
//! A fact about a permanent that ends with the turn (a loyalty ability was activated, it
//! entered this turn) is a tracker keyed by object, not a memo with an expiry. A memo is
//! written once, as the object is cast or enters, and read by that object's own abilities;
//! a tracker is reset whole by the turn and exists only in a game with a card that reads
//! it. Kept as memos, each turn's reset would walk a keyed list and each read search it;
//! as a tracker the fact is one bit of a set of slots. The list of kinds
//! ([`trackers::Tracker`]) is closed and holds what a card of the pool reads. How many
//! times a player did something this turn (spells cast, cards drawn, cards drawn in their
//! draw step, life lost) is the store's second shape, a count kept for each player
//! ([`trackers::Count`]), noted with [`State::count`] and read with [`State::counted`]. A
//! count of the whole game, or one that outlasts the turn, joins with a shape and a span of
//! its own.
//!
//! ### Shapes, capacities and bytes
//!
//! | Store | In [`Small`] | Entry | Capacity | Bytes | In [`Large`] |
//! | --- | --- | --- | --- | --- | --- |
//! | Effects | a queue in the order the effects began, and a mask of the kinds live in it | 24 | 64 ([`effects::EFFECTS`]) | 1,552 | a `Vec` of 32-byte entries |
//! | the keyed slots, shared by every store | one set of slots | | | 32 | 128 |
//! | Effects' locked-in sets | a table of sets of slots, which an entry names by index; entries on equal sets name one place, an empty set is a free place, and the table ends at its last set in use | 32 | 4 ([`effects::SETS`]) | 136 | a `Vec` |
//! | the rules changed for each player | two sets of rules for each: those of the permanents' static abilities, stored with the layer results, and those of the Effects store's entries, its index | 8, a bit for each rule change the game numbered | 2 players, twice | 32 | the same |
//! | Memos | a queue of (slot, memo) and a mask of the kinds live in it | 4, of the 4 allowed | 32 ([`memos::MEMOS`]) | 136, of the 136 allowed | a `Vec` of 4-byte entries |
//! | Trackers | a set of slots for each kind keyed by permanent | 32 | 3 kinds | 96 | 128 each |
//! | Trackers' counts | a byte for each player and kind of count, padded to the sets' alignment | 1 | 5 kinds, 2 players | 16, of which 10 used | the same |
//! | Counters | a queue of (slot, kind, count), in the order each kind was first put on its object | 3 | 32 ([`counters::COUNTERS`]) | 97, of the 104 allowed | a `Vec` |
//!
//! A full fixed-layout store returns [`fixed::Full`] so the game can retry in `Large`. A list that
//! cannot fill says why in a comment and takes [`layout::Queue::push_bounded`], which checks the
//! argument in debug builds; a list a heuristic samples takes [`layout::Queue::push_if_room`]; the
//! `discarded-push` check in the `names` lane refuses a push whose result is bound to `_` in the
//! kernel, `vellum_engine` and `vellum_cards` outside their tests. A locked-in set is 32 bytes, so
//! the sets are a table of their own and never part of an entry. Counter kinds cannot be fields of
//! each of 255 objects, so all but the three hot kinds are a keyed table.
//!
//! The table of grants is not a store: the layers write it with their results
//! ([`State::grant_rows`]). It holds a row of 4 bytes (card, grant and source) for each
//! effect in effect that grants an ability, at most 16 ([`state::GRANTS`]) in 65 bytes, and
//! each permanent's layer result has a two-byte mask of the rows that grant it one
//! ([`state::Derived`] `granted`), which is 38 bytes in `Small`, asserted in its file. The
//! four two-byte slots the mask replaced cost 512 bytes over the 128 layer results.
//!
//! The table also indexes the abilities lent by each row after the layers run. A row shares
//! this index across its borrowers. A donor entry takes two bytes in `Small`: one for the
//! card and one for the face and ability index. Rows whose filters read live inputs, or whose
//! abilities do not fit the index, still read their donors from the zones. A mask names the
//! rows that may grant mana, so the mana solver checks the borrower's mask against it.
//!
//! `size_of::<State<Small>>()` is at most 22 KiB, which [`State`] asserts. New card state goes
//! to a store, so a mechanism that needs a field of its own must take bytes back first. The
//! room under the ceiling is not for card state.
//!
//! ### Affected sides and payloads
//!
//! An effect is started as one value, [`effects::Continuous`]: what it does with what it
//! does it to. Its variants are the pairs the game has a meaning for (a layer change, a
//! zone-change replacement, a permission to cast and a cost change on one object; a rule
//! change on a player or an object, [`effects::Subject`]), so no caller can write another,
//! and [`State::start_effect`] takes nothing else. The mutators are the only way into the
//! store, so every entry is one of those pairs or a layer change on a locked-in set, and a
//! reader meets no other: [`State::layer_effects`] gives the permanents each change is on
//! ([`effects::Permanents`], one or a set), [`State::rule_applies`] asks about a
//! [`effects::Subject`], and the queries by kind give what their kind is on.
//!
//! An entry keeps the pair as two halves, the affected side ([`effects::Affects`]) and
//! the payload ([`effects::Payload`]), because the pair as one enum is 32 bytes in
//! [`Small`] and the two apart are 24 (a layer change is 16 bytes
//! with an alignment of 8, so a variant holding it beside what it is on is 24 before the
//! entry's source, timestamp and duration). Both stay public to read, for a view, a tool
//! and a comparison of two games.
//!
//! The affected side is one of four: an object, named by slot and
//! incarnation, a player, and a locked-in set, by its index in the store's table (built);
//! the game, which joins with its first user, since no card yet changes a rule for
//! everyone. The fields are the variant's own, so every side fits four bytes.
//!
//! A locked-in set is the objects one effect affects when it affects several (see [CR 611.2c], "the set
//! of objects it affects is determined when that continuous effect begins. After that point, the
//! set won't change."): [`State::start_effect_on_set`] starts one entry for each part of the
//! effect, all with one timestamp (see CR 613.6, 613.7), for the permanents it is given, and the
//! layers apply it to each member
//! ([`State::locked_in`]). A set holds slots, not incarnations: a member that ends leaves its set
//! where every stored thing about it ends ("Duration and expiry"), so whatever a set holds is still
//! the object it was, and a card that comes back is no member. The effect ends with its duration or
//! with its last member. Effects that begin on equal sets, the parts of one effect among them, name
//! one place in the table, since whatever changes a set changes equal ones alike. The place is free
//! again when the last entry that names it ends. Only an effect on two objects or
//! more takes a place: on one it is an entry on that object for each part, the
//! same effect, and on none it never begins. A set is affected by a layer change alone, as a player is by a rule change alone (the
//! store's invariants, which the mutators' arguments keep): nothing else the cards do is one effect
//! on several objects, and each query by kind would otherwise search the sets. A caller cannot
//! start an effect on a place of the table: only [`State::start_effect_on_set`] and
//! [`State::start_rule_among`] name one, and each finds it from the members it is given. The second
//! keeps beside a player the permanents that a rule change leaves alone, and its entry goes on once
//! none is left.
//!
//! Its payload ([`effects::Payload`]) is a layer change, a zone-change replacement or a
//! rule change, a permission to cast, a cost change, a regeneration shield, a prevention
//! shield, a player-controlling effect ([`effects::control`]), an extra turn
//! ([`effects::extra_turn`]) or the note of an object that dealt damage this turn
//! ([`State::note_damage_source`], [`State::note_damage_to_player`], [`State::note_damage_by`]). A prevention shield is a payload on a player besides a rule
//! change, control and an extra turn, and names the source of damage chosen for it, if any, by an [`object::ObjectRef`] that stops
//! matching once that source changes zones. One that covers permanents
//! names a filter instead, which is asked of each permanent as damage would be dealt to it. A payload is a
//! resolved kernel type: every word of the card that needed the resolving ability to
//! settle it is settled, as [`store::Duration`] names the player "your next turn" means. A
//! rule change is one the game numbered ([`rule_changes::RuleId`], a byte), which names no
//! player: the affected side is who it applies to. [`effects::LayerChange`] is the resolved form of `vellum_card`'s
//! `Modification`, whose `Control` names no seat: [`effects::LayerChange::resolve`] gives
//! it the ability's controller. A payload is at most 15 bytes and names no slot, so an
//! entry stays 24 bytes, which the store's file asserts, and converts to another layout
//! with no code of its own.
//!
//! An entry whose affected side is one object and whose payload is
//! [`effects::LayerChange::ModifyPt`] may be the sum of several `ModifyPt` effects that
//! [`State::start_effect`] began from the same source on that object with the same duration:
//! layer 7c additions commute (see [CR 613.4c](https://yawgatog.com/resources/magic-rules/#R6134c)
//! and see [CR 613.7](https://yawgatog.com/resources/magic-rules/#R6137)), so when both sums fit in
//! [`layout::Layout::Pt`] the store adds them into the existing entry instead of pushing
//! another, and starts a new entry only if either sum would overflow.
//!
//! ### Duration and expiry
//!
//! Two things end what is stored, each written once ([`store`]):
//!
//! - **A duration ends.** [`State::expire`] ends everything, in every store, that lasts for
//!   the [`store::Duration`] it is given. The rules call it as that moment comes, since the
//!   kernel moves the turn and holds none of its rules: with "until your next turn"
//!   ([`store::Duration::until_your_next_turn`]) of the active player as a turn begins and
//!   `EndOfTurn` in the cleanup step. A player-controlling effect or extra turn is
//!   `Indefinite`: its turn takes it (see CR 724.1b). So is the note of an object that dealt
//!   damage this turn, which [`State::begin_turn`] ends.
//! - **An object ends.** "While the card stays in its zone" is no duration: whatever is
//!   stored about an object ends with it
//!   (see [CR 400.7]), inside the three
//!   chokepoints that bump an incarnation ([`State::move_object`],
//!   [`State::cease_to_exist`], a shuffle's rebind). `State` keeps the set of slots any
//!   store has an entry about, the members of the locked-in sets among them, so the move
//!   tests one bit and calls nothing else: it pays for the sets only while an object of
//!   one moves. This replaces three sweeps, all gone: a drop of stale effects, one of
//!   the turn's permissions and one of the cast value of X. A permission to
//!   cast a card "for as long as it remains exiled" is an entry of no stated duration on
//!   the card: it ends as the card leaves.
//!
//! Memos clear the same way, as their object ends. A card "exiled with" a permanent names that
//! object by a [`memos::Link`], as each memo holding one does ("Object references"): an ability of
//! it still on the stack finds the card after it has left (see CR 607.2a), and a new object in the
//! slot does not (see CR 400.7). As an object arrives in a slot, the move ends the links with its
//! byte (`State::forget_links_to`), behind one AND.
//!
//! Counters end the same way (see [CR 122.2]: "Counters on an object are not retained if that object
//! moves from one zone to another."): the move resets the object's fields and ends its rows of the
//! table with everything else stored about it. A row also ends with its last counter, so the table
//! holds no row of none.
//!
//! Trackers of this turn are cleared whole as the turn begins, inside
//! [`State::begin_turn`] with the lands played, and a permanent's bits as it leaves the
//! battlefield, in the arm of the move that already unlists it. So the Trackers store keys
//! no slot: among the keyed slots, every permanent that entered this turn would leave by
//! the stores' rare path. A tracker lasts for no [`store::Duration`] either: the turn it
//! is of ends where the kernel begins the next.
//!
//! ### Indexing and what an absent kind costs
//!
//! Each store keeps a mask of the kinds live in it, kept by the mutators that add and end
//! entries, so a reader of a kind with nothing live stops at one AND of a byte the state
//! already has in cache. That is exact where a [`GameTable`] bit could only bound it (a
//! Rust body is opaque to the table), so the kinds of effect and memo have no capability
//! bit. [`table::Capability`] holds what no live entry can say, found once in
//! [`GameTable::new`]: whether a card of the game reads a tracker, so [`State::track`], the
//! rules' write, is behind [`GameTable::can`]. Whether a permanent's static ability changes
//! a rule for players is a bit of the listener mask the layers fold from the battlefield
//! ("Static rule changes").
//!
//! | Hot read | With the kind absent | With it live |
//! | --- | --- | --- |
//! | the layers' loop over effects ([`State::layer_effects`]) | one AND of the store's kinds | one pass over the store's entries, at most 64 of 24 bytes, skipping other kinds; for an entry on a set, a pass over the battlefield testing each permanent's bit |
//! | the Effects store's replacements of a move, read by the rules' `replacement::moving` ([`State::move_replacements`]) | one AND | one pass comparing each entry's affected object |
//! | a proposal's match against the permanents' static replacement abilities (the rules' `replacement`: a move, an entering, a draw, damage) | one AND of the state's replacement mask ([`State::replacing`]) with the proposal's [`event::ReplacementKind`] | for each permanent whose face replaces that kind ([`query::Copiable::may_replace`]), its abilities, each asked [`State::has_ability`] |
//! | "does this object have this ability" ([`State::has_ability`]), "does this land make its card's mana" ([`State::makes_card_mana`], [`State::intrinsic_mana`]) | one test of a flag the layers store: no effect removes abilities or changes land types | the permanent's layer result, out of line |
//! | an object's last-known information ([`State::last_known`]) | no read without an ability that needs a departed permanent's characteristics | a pass over the table's rows, at most 16 |
//! | what a player may cast ([`State::cast_permissions`]) and what a spell costs more ([`State::cost_increase`]) | one AND each | one pass; a hand's cards need no entry |
//! | the zone move's reset | one bit test of the keyed slots | each store ends its entries about the slot, out of line; an arrival also tests the Memos kinds for a link to the slot |
//! | the turn's reset | Effects: the store's length read twice a turn. Trackers: thirteen words cleared, since the kernel begins the turn with no table to ask | Effects: one pass. Trackers: the same thirteen words, in place of two flags on every permanent |
//! | [`State::signature`] | one bit test of the keyed slots, and one of the two bits as two objects are compared (`store::Stored`) | out of line, the two objects' memos, their rows of counters and the effects on them compared: a permanent's layer results show what its effects make of it now, not for how long |
//! | "is a rule change of this kind in force" ([`State::rules_for`], [`GameTable::rules_of`]) | for a player, their two sets of rules joined and one AND with the table's set of the kind, which is the whole answer; for a permanent, one AND of the table's rules of its card and one of the store's kinds | for a permanent, a second AND of the rules of the face that is up, or one pass over the store's entries |
//! | an event's match against triggered abilities (the rules' `stack::trigger::match_event`) | one AND of the kinds any card of the game listens to ([`GameTable::listens_any`]) | one AND of the battlefield's listener mask; then, for each permanent whose card listens to the kind, the listeners of that kind on the face that is up ([`GameTable::listeners`]), and no other ability of it |
//! | the same match against abilities that work outside the battlefield ([`listener::AWAY`]) | one AND of the kinds they listen to ([`GameTable::listens_away`]) | the membership of the zones some card works in ([`GameTable::zones_away`]), each slot's card's zones read once ([`GameTable::works_away`]), then its listeners of the kind ([`GameTable::away_listeners`]): the state keeps no set of these objects, which the zone move would have to keep with no table to ask |
//! | a zone move's look-back match and snapshot (the rules' `stack::trigger::match_look_back`, see CR 603.10a and see CR 608.2h) | one AND of the table's capabilities for leaves-the-battlefield triggers and token copies of an ability's own permanent | the move's list supplies the departing permanents. A row is kept when an ability triggers on one or an unresolved ability can make a token copy of its departing source |
//! | forgetting last-known information as a player would receive priority ([`State::forget_last_known`]) | one test of the length of each of its two tables | out of line, a pass over the waiting triggers, delayed triggers and stack for each row |
//! | state triggers (the rules' `stack::trigger::match_states`, at each state-based check and after each instruction of a resolution) | one AND of [`event::EventKind::State`] with the kinds any card listens to | one test of [`State::states_due`], which storing the layer results sets: a condition that is [`static_ability::watched`] can begin to hold only then. When due, or in a game with [`table::Capability::UnwatchedStateTrigger`], as the match of an event, then for each such ability a pass over the waiting triggers and the stack for the same source and ability, so nothing is stored to say it triggered |
//! | the layers' search for the rules static abilities change for players | no candidate in the permanents' replacement masks ([`event::Replaces::PLAYER_RULE_CHANGE`]) | the candidate permanents' rules and conditions, after applying the layers |
//! | the characteristics of an object off the battlefield ([`State::colors`], [`State::types`] and the rest) | one test of the length of the list of effects that reach other zones ([`query::zone_characteristics`]) | out of line, the copiable values and then each effect in the list whose filter accepts the object |
//! | whether a card in a graveyard has escape ([`State::escape_from`]), which casting asks of the caster's graveyard at each priority | one test of the length of the same list, before the graveyard is read | out of line, for each card, each escape the list holds whose filter accepts the card |
//! | a mana ability activated only as an instant, which priority offers on its own ([`table::is_instant_mana`]) | one AND of the table's capabilities ([`table::Capability::InstantMana`]) | out of line, a pass over the player's permanents |
//! | a source's second way to make mana, by sacrificing itself, as the mana solver forms its classes ([`table::Capability::SacrificeAlternative`]) | one test, once per solve, of the table's capabilities | out of line, the abilities read once more of each source whose face has such an ability ([`table::FaceFacts::has_mana_beyond_tap`]), and of each other source, those granted to it |
//! | the power and toughness of an object off the battlefield ([`State::power`], [`State::toughness`]) | one AND of the table's capabilities ([`table::Capability::DefinesPt`]) | out of line, the copiable values and then each characteristic-defining ability of the object's face, its amount evaluated ([`query::defined_power`]) |
//! | a permanent's protection, read by damage, targets, blocks and attachments ([`State::protection`]) | one AND of the state's replacement mask ([`event::Replaces::PROTECTION`]), which the layers set when an effect that gives protection applied | the permanent's layer result read, and the source's colors |
//! | a tracker or a count ([`State::track`], [`State::tracked`], [`State::count`], [`State::counted`]) | one AND of the table's capabilities where the rules would write it; a read finds an empty set or zero | a bit set or tested, or a byte written or read |
//! | a count of counters ([`State::counters_of`]) | of a kind the object keeps in a field, one read; of any other, one bit test of the keyed slots | one pass over the table's rows, at most 32 of 3 bytes |
//!
//! What the stores cost the rollout benchmark, measured as each was built:
//!
//! - The bit test of the keyed slots in the zone move and the turn's two expiries cost about
//!   0.03%. The store's place in [`State`] matters: in the field order the compiler chose, the
//!   loops that read fields whose offsets had moved counted 0.9% more.
//! - Finding a player's sorcery-speed limit by walking the battlefield at each priority
//!   decision was 1.75% of the count. The layers' pass that keeps the rules the static
//!   abilities change ("Static rule changes") costs a fifth of that, and runs only with such a
//!   permanent out.
//! - Reading the tracker for a loyalty ability at each decision that offers one cost 0.46%:
//!   a load and a bit test where a flag of the object in hand was a test. The table of
//!   counters cost 0.06%, a read behind the keyed bit where a field was read.
//! - [`State::signature`] compares all three stores through one view behind the keyed bit
//!   (`store::Stored`), out of line, which is cheaper to build for each candidate than a view
//!   of each store.
//!
//! The table of counters has no mask of kinds and no capability bit: a read is of one
//! object, and the keyed slots already say whether anything is stored about it.
//!
//! ### Static rule changes
//!
//! Whether a rule change applies to a player or a permanent now is asked the same way whether a
//! static ability or a resolved effect makes it (see [CR 613.11]: "Some continuous effects affect game
//! rules rather than objects."):
//!
//! - A rule change is the vocabulary's data (`vellum_card`'s `RuleChange`: who may or may
//!   not do what, and when), and any number of cards may say any number of them. A game
//!   numbers those its own cards name as its table is built ([`rule_changes`]): a static
//!   ability names the one it makes, and an ability whose effect starts one names that
//!   ([`GameTable::rule`], [`GameTable::rule_id`]). The table's rule changes of each card
//!   and face, the state's for each player and an effect's payload are those numbers, a
//!   set of them one word ([`rule_changes::Rules`]). The table refuses a rule change the
//!   rules have no check for ([`rule_changes::RuleKind::of`], [`rule_changes::Unchecked`]), and
//!   keeps the set of each kind they do check ([`GameTable::rules_of`]).
//! - The rules ask by kind: the rule changes in force for a player
//!   ([`State::rules_for`]) held against those of a kind is one AND, the whole answer
//!   while none of that kind is in force, and only when one is does the check read what
//!   it says (the spells its filter accepts). A change of a kind that is asked of the
//!   permanent with the ability is its face's ([`query::Copiable::rules`]), and its
//!   condition is kept with its number ([`GameTable::rule_condition`]).
//!   [`State::rule_applies`] answers for one numbered rule change, for tools and tests.
//! - A static ability's change for players is kept current with the layers, never found
//!   by walking the battlefield as the rules ask. A card with such an ability has
//!   [`event::Replaces::PLAYER_RULE_CHANGE`] in its replacement mask, which the layers'
//!   pass reads while initializing the layer results. The bit identifies the permanents
//!   whose rules the layers evaluate once control is settled. If an effect removed any
//!   abilities, the pass checks which permanents still make rules. It stores the sets for
//!   each player as it finishes ([`derive::Rederive::finish`], with `replacing`). The sets
//!   are current while the layer results are, and a read while they are stale panics in
//!   debug builds, as a read of a layer result does. The contract first gave this a
//!   [`table::Capability`], which says what a game's cards could do; the mask says what
//!   the permanents on the battlefield do now, and costs a game with such a card nothing
//!   while none is out.
//! - A resolved effect's change for a player is an [`effects::Payload::Rule`] entry on
//!   that player. The Effects store keeps its own set of each player's rules, exact from
//!   the moment an entry starts or ends, so starting or ending one changes no layer input
//!   and the two sets never need each other. With a set for each source, an effect that ends
//!   dirties nothing and each owner checks its own (the store's invariant, the engine's reference recompute).
//! - A rule change about the permanent with the ability asks its copiable values, which
//!   a face-down permanent has none of. The Effects store keeps entries on an object too
//!   ([`State::effect_rules_on`]), with [`effects::Affects::Object`] and
//!   [`effects::Payload::Rule`]. A resolving effect starts one only for a combat
//!   requirement or restriction about a creature, one of
//!   [`rule_changes::RuleKind::OF_A_CREATURE_IN_COMBAT`] ("target creature must be blocked
//!   this turn if able"), on each creature the rule is about as the effect resolves. The
//!   entry ends with its duration or when the creature leaves the battlefield, as any entry
//!   on an object does. The table refuses an ability whose effect would start any other
//!   kind asked of a permanent.
//! - A change whose meaning depends on its permanent, a value it chose as it entered, as
//!   "sources with the chosen name" does ([`rule_changes::RuleKind::CantActivateNamed`]), or
//!   its controller, for whom a filter is read, as "activated abilities of artifacts your
//!   opponents control" does ([`rule_changes::RuleKind::CantActivateFiltered`]), is numbered
//!   once for the game like any other. Its check finds the permanents that make it only
//!   once it is in force for the player, and reads each one's [`State::chosen`] or filter.
//!   Only a static ability may make one: the table refuses an effect that would start it.
//! - A change to what casting some spells costs ([`rule_changes::RuleKind::SpellCost`]: an
//!   increase, a reduction or a floor) applies to players but is asked of the permanents
//!   that make it, since its condition ("as long as this artifact is untapped") is the
//!   ability's and the layers read none. In a game whose cards make none, the total cost
//!   asks one test of the table's set; in one whose cards do, it walks the battlefield
//!   for the makers. Only a static ability may make one.
//! - "Can't" beats "can" (see [CR 101.2])
//!   in the rules that read two changes together, not here: each rule is its own bit.
//! - Which permanent makes a change, to tell a player why, is asked only once it is known
//!   to apply (the rules' `continuous::rule_change::maker`).
//!
//! ### What a store implements once
//!
//! `store::Store`, in the store's own file, with `Clone` and equality, which it derives,
//! `Hash` and [`relayout::Relayout`]. Nothing below grows with a new kind of entry. A new
//! kind is its own entry and its reader, and the compiler asks for no more (tried with a
//! scratch kind in each store): of effect, a variant of [`effects::Continuous`]
//! and of [`effects::Payload`], and its bit of the store's kinds; of memo, a variant of [`memos::Memo`] and its arm in
//! each of the memo's own methods; of tracker, an entry of the list in [`trackers`] and
//! the [`table::Capability`] of its name, with how a card is found to read it; of counter,
//! an entry of `vellum_card::counter_kinds`.
//!
//! | Once | Where |
//! | --- | --- |
//! | the store of a new game | `Store::empty`, named once in [`State::empty`] |
//! | the copy | `Clone`, named once in [`Large::clone_state`]'s destructure, so the compiler finds a new store; `Small` copies the state whole |
//! | the hash | `Hash` of the entries and not of the store's indices (its kinds, the keyed slots), so a hash of a state is a hash of the game: [`State`]'s own `Hash` feeds its fields in a fixed order whatever order they are laid out in, which `vellum_bench`'s pin of its corpus holds to |
//! | another layout, and what does not fit one | [`relayout::Relayout`] and `Store::fits`, from [`State::fits`] |
//! | the invariants | `Store::check`, from [`State::check_invariants`]: every entry about an object names its current incarnation, the kinds mask agrees with the entries, a tracker is of a permanent and of none in a game no card of which reads it, a row of counters is of one kind once for an object, of a kind no object keeps in a field and never of none, and the keyed slots are exactly the stores' keys |
//! | the save description | `Store::lingering`, from [`State::off_board`], which a checkpoint records, the Effects store's with the words and the order saves hold for a permission to cast and a rule change. A memo of a permanent's spell is none of it: the one a later turn reads, a cost a static ability asks about, is saved with the permanent, as its counters are |
//! | what a player may see | one accessor on [`Observation`] in the store's file ([`Observation::effects`], [`Observation::memos`], [`Observation::tracked`], [`Observation::counters`]): an effect is public, a memo and a counter as public as their object, a tracker as public as the battlefield |
//! | an object ending, a duration ending | `Store::forget` and `Store::expire`, from the two moments above; the Trackers store's `forget` from the move's leaving of the battlefield, since it keys no slot |
//! | [`State::named`] | `Store::names`: the slots an entry names other than as the object it is about, as a card in exile remembers what exiled it. Three stores answer none; the Memos store answers behind its kinds, and its invariant holds a kind of memo that names a slot to the bit that says so |
//! | [`State::signature`] | compares what the stores hold about the object (`store::Stored`, which names each keyed store once): behind the keyed bit, its memos ([`memos::MemosOf`]), the counters it keeps in no field ([`counters::CounterRows`]) and the effects on it, alone or as a member of a set ([`effects::EffectsOn`]); for a permanent, what is tracked of it ([`trackers::Tracked`]). So no rule keeps a list of the objects an effect tells apart |
//!
//! ### The API
//!
//! A write is a [`State`] mutator, `#[inline]` and generic over the layout:
//! [`State::start_effect`], [`State::start_effect_on_set`], [`State::remember`],
//! [`State::track`], [`State::add_counters`], [`State::remove_counters`] and
//! [`State::expire`]. One whose change a player sees
//! returns its [`event::Event`] and pushes nothing; starting or ending an effect is no
//! event of its own, since the rules announce what it is part of, as they do a change of
//! control. The mutator that changes a layer input sets `derived_dirty` itself. A store
//! that is full returns [`fixed::Full`]. Reads are queries by kind
//! ([`State::layer_effects`], [`State::move_replacements`], [`State::rule_applies`],
//! [`State::cast_permissions`], [`State::cost_increase`], [`State::paid`],
//! [`State::x_of`], [`State::linked`], [`State::exiled_until`], [`State::tracked`],
//! [`State::counters_of`]), with [`State::effects`], [`State::effects_on`],
//! [`State::memos`], [`State::trackers`] and [`State::counters`] for tools, tests and
//! views. No `&mut` to a store leaves the crate.
//!
//! ## Sets and orders
//!
//! Outside the kernel a [`Bitboard`] is a set: union, intersection, difference, `contains`,
//! `count`, `is_empty`, [`Bitboard::any`], [`Bitboard::all`], [`Bitboard::at_least`],
//! [`Bitboard::filter`], [`Bitboard::sum`], [`Bitboard::fold`], [`Bitboard::min`],
//! [`Bitboard::max`], [`Bitboard::any_pair`], [`Bitboard::sorted`] and [`Bitboard::sole`] give
//! order-independent answers. A fold uses an order-independent operation such as union.
//! The kernel owns iteration by slot. Ask for a game order by name:
//!
//! | Order | Query |
//! | --- | --- |
//! | the battlefield, as permanents entered it | [`State::battlefield`] |
//! | a library, top first | [`State::library_from_top`] for objects, [`State::library_cards_from_top`] for cards |
//! | the stack, from the top or bottom | [`State::stack`] |
//! | a graveyard, as cards were put there (see CR 404.2) | [`State::graveyard`] |
//! | players in turn order (see CR 101.4) | [`State::players_in_turn_order`] and the others under "Players" |
//! | a batch, in an order no seed decides: permanents as they entered, then library cards top first, then the rest by name | [`State::in_game_order`] |
//! | a hand, by card definition | [`State::hand_by_definition`] |
//! | the sources of one class of a mana payment, by definition, then as they entered the battlefield | [`State::mana_payment_sources`] |
//!
//! Per-object mutations use [`State::in_game_order`], which returns [`fixed::Full`] if the
//! batch exceeds the queue. [`SlotId::all`] enumerates storage and [`SlotId::pool`] finds free
//! slots for tokens, spell copies and cards brought into the game. Ascending slot order indexes
//! a recorded [`decision::Choice`], and [`decision::collapse()`] picks one of interchangeable objects.
//!
//! A stack entry's targets are named the same way: a [`state::TargetPlace`] is a target's
//! place in the entry's list, a [`state::TargetPlaces`] is a set of them with `insert`,
//! `contains` and `is_empty`, and [`state::placed`] gives the targets with their places in
//! the order they were chosen (see CR 601.2c).
//!
//! ## Queries
//!
//! Other crates read derived answers, not fields ([`query`]). A slot's definition index has
//! no getter outside the crate, and an object none for its base controller: each is asked
//! for by the rule that wants it. [`State::base_controller_at`] takes a battlefield position.
//! The layers start from that controller and a checkpoint saves it.
//!
//! | The rules ask | Query |
//! | --- | --- |
//! | the card that represents an object: nothing for a token (see CR 111.1, 111.6) | [`State::card_behind`] |
//! | what it is before any other effect, and what a copy of it would be (see CR 707.2); for a merged permanent, its top card's face and every ability of its other cards (see CR 731.2a, [`Copiable::merged_faces`]), whose other cards are [`State::pile`] | [`State::copiable`], a [`Copiable`] |
//! | the definition and face it has the values of, for what the card table keeps per definition and no copy exception changes | [`State::definition`], a [`definition::Definition`]; its power and toughness before the other layers, [`State::copiable_pt`] |
//! | its mana value: a spell's with its X (see CR 202.3e), a transformed permanent's front face's and a copied back face's 0 (see CR 712.6d) | [`State::mana_value`] |
//! | who controls it: a permanent's layer result, a spell's caster, elsewhere the owner (see CR 108.4a) | [`State::controller`] |
//! | its power and toughness: the layer results on the battlefield, elsewhere the copiable values and then its characteristic-defining abilities, which work in every zone (see CR 604.3, [`query::defined_power`]) | [`State::power`], [`State::toughness`] |
//! | its colors, card types, supertypes and subtypes: the layer results on the battlefield, elsewhere the copiable values and then the continuous effects that reach other zones ([`query::zone_characteristics`]) | [`State::colors`], [`State::types`], [`State::supertypes`], [`State::has_subtype`] |
//! | its keywords: the layer results on the battlefield, the copiable values elsewhere | [`State::keywords`] |
//! | whether it has an ability of its face: a permanent may have lost it (see CR 613.1f); elsewhere it has them all | [`State::has_ability`], [`State::has_every_ability`] |
//! | whether a card off the battlefield has escape from an effect that reaches it (see CR 702.138a) | [`State::escape_from`] |
//! | the mana its basic land types make (see CR 305.6, 305.7) | [`State::intrinsic_mana`] |
//! | the colors and card types a permanent has protection from | [`State::protection`], and the other qualities an effect gives it [`State::protection_rows`] |
//! | what an object that left was as it last existed (see CR 603.10a) | [`State::last_known`] |
//! | what the color words and subtypes its text names read as after text changes (see CR 612.1); every reader of such a word ([`vellum_card::words`]) takes them | [`State::words_of`] |
//! | the objects another record of the state names, which no twin stands in for (architecture §7.2) | [`State::named`] |
//! | every ability it has now: its face's own it has not lost, then those granted to it (see CR 613.1f) | [`State::abilities`], [`State::has`] |
//!
//! The kernel's filter evaluation and every reader of an object that may be off the
//! battlefield ask these. A reader that holds a permanent in a walk of the battlefield (the
//! state-based actions, combat, the mana solver) may take its layer result
//! ([`State::derived`]) instead, which is the same answer. An ability granted by another
//! permanent's effect is a bit of the [`state::Derived`] `granted` mask naming a row of the
//! table of grants, which [`State::has_ability`] does not answer for; the `k`th granted
//! ability ([`vellum_card::ObjectAbility::Granted`]) is that of the `k`th set bit
//! ([`State::granted_ability`]). Trigger matching also reads granted battlefield abilities.
//!
//! A [`Copiable`] is a definition, the face of it that is up and the exceptions of the copy
//! effects that made it ([`copiable::additions::Addition`], see CR 707.9b): three in `Small`, a fourth
//! [`fixed::Full`]. An addition names an exception by the card whose face lists it and its
//! place in that list ([`vellum_card::Face::excepts`]), so copying takes the exceptions with
//! the rest and appends the copier's own, and no reader walks a chain of copies. It answers with the face's characteristics ([`Copiable::face`], the blank
//! ones for a face-down permanent, see CR 708.2), the table's facts about that face, its name,
//! and its power and toughness. It never hands out the index it holds:
//!
//! - [`Copiable::record`] is the index and face a record keeps and a token copy is made of,
//!   which for a face-down permanent are the public blank card's, never its hidden card's.
//!   [`State::make_token`] takes a `Copiable`, so no token is made of an index read off an
//!   object.
//! - [`Copiable::key`] is a [`query::DefinitionKey`]: it compares, orders and indexes a
//!   table kept per definition, and names no card.
//! - [`Copiable::turned`] asks the same of another face: the spell a card would be cast as,
//!   or the permanent it would enter as.
//!
//! What only a card has is asked of [`State::card_behind`], which a caller must answer for a
//! token too: the faces it may be cast or played with, the cost to turn it face up.
//! [`State::definition_name`] is the definition's name whichever face is up, for an order
//! no seed decides and for tools. A player's view goes through [`Observation::card`], which
//! is nothing for a card its viewer does not know. The queries cost what the reads they
//! replaced did: none caches anything in the state.
//!
//! ## Format
//!
//! [`format::Format`] is the shape of a game: the seats and teams, starting life and hands,
//! mulligans, first draw, the turn's steps, land plays, hand limit, zone ownership, deck roles
//! and losses. [`GameTable::format`] gives it to the rules. `Format::CONSTRUCTED` is its one
//! value, and `Format` is zero-sized, so every getter is a constant and rollouts read
//! nothing for it. A second value needs `Format` to carry data first. The rules read the
//! starting life, opening hand, mulligan, first draw, hand limit, land plays, losses and
//! seats; the turn plan fills from `TurnStep::ALL`, and nothing reads the zones yet. The
//! poison threshold is read only in a game with a card that uses player counters.
//!
//! ## Players
//!
//! Rules code uses the state's sets and orders. [`PlayerSet`] has no order of its own.
//!
//! | The rules ask | Query |
//! | --- | --- |
//! | every player (see CR 102.1) | [`State::players`] |
//! | a player's opponents (see CR 102.2, 102.3) | [`State::opponents_of`] |
//! | a player's team, with those who have left, and the teammates still in the game (see CR 102.3) | [`State::team`], [`State::teammates_of`] |
//! | whether players are named by a card's words, or are opponents | [`State::is_for`], [`State::are_opponents`] |
//! | who acts for a team (see CR 805.2), who loses with a player (see CR 810.8a) | [`State::primary`], [`State::lose_together`] |
//! | the defending players of this turn's combat (see CR 506.2, 802.2) | [`State::defending_players`] |
//! | the defending player an attacker attacks (see CR 508.5) | [`State::defending_player`] |
//! | whether it is a player's turn, and whose turn it is: one player, or a team that shares its turns (see CR 805.4a) | [`State::is_active`], [`State::active_players`] |
//! | the next player in turn order, who gets priority on a pass (see CR 103.1, 117.3d) | [`State::next_player`] |
//! | whose regular turn follows a player's (see CR 103.1, 805.4) | [`State::next_turn_after`] |
//! | whom an extra turn, a skipped turn or the control of a turn waits for (see CR 805.8) | [`State::turn_takers`] |
//! | players in the order they act, from the active player (see CR 101.4) | [`State::players_in_turn_order`] |
//! | the same from a named player, as from the starting player (see CR 103.5) | [`State::players_in_turn_order_from`] |
//! | players by seat: a decision's candidates, the events of one simultaneous happening | [`PlayerSet::in_seat_order`] |
//! | who knows an object's identity | [`State::who_knows`] |
//! | every object in a zone, whoever owns it (see CR 400.1) | [`State::in_zone`] |
//!
//! Saves and `decisions_never_change` pin seat order. Use it to list players, or document
//! why the order does not affect the result.
//! Each of these answers for the two-player game, and its rustdoc cites the rule that
//! changes the answer with more players: no multiplayer logic is written.
//! `Seat` has no `opponent`: a rule asks the state for `opponents_of`, `defending_players` or
//! `next_player`. A test at a table of two names the other seat with a helper of its own.
//!
//! ## Layouts
//!
//! How many players a game has, how many cards a deck, a library and a graveyard may hold,
//! how many objects occupy the shared pool at once, how many objects there are in all and
//! how many distinct cards a game contains are parameters of the [`Layout`], and nothing
//! outside the layouts assumes them:
//!
//! | parameter | where a layout sets it |
//! |---|---|
//! | players | [`SlotId::PLAYERS`] of its slots; [`Layout::PerPlayer`], the table with one entry each |
//! | deck, library and graveyard size | [`SlotId::DECK_SLOTS`]; [`Layout::Deck`], the queue that long; [`SlotId::SHARED_DECK_SLOTS`] for a shared deck, which [`Layout::Piles`] has room for |
//! | tokens, spell copies and cards brought into the game | the pool, [`SlotId::POOL`] to [`SlotId::COUNT`]: [`SlotId::pool`], [`Layout::TOKEN_POOL`] |
//! | objects in all | [`SlotId::COUNT`] |
//! | distinct cards, tokens and emblems among them | [`CardId::COUNT`] of [`Layout::Card`], the game index a state stores |
//!
//! [`Small`] is two players, 100-card decks, 255 slots and 255 distinct cards (a one-byte
//! [`CardIx`]), and stays near 20 KiB; [`Large`] is up to [`Seat::MAX`] players, 256-card
//! decks, 2,048 slots and 65,535 distinct cards (a two-byte [`LargeCardIx`]). Code generic over
//! the layout asks `L::Slot` and `L::Card` and builds `L::PerPlayer` and `L::Deck` values. A
//! game's own seat count is its [`GameTable::seats`], and who of them is still in the game is
//! [`State::players`] ([`Layout::Seating`]): code walks those, never every entry of an
//! `L::PerPlayer`, whose entries past the seated players' keep their starting values.
//!
//! The numbering of slots belongs to the slot type, not to the layout beside it, so a
//! conversion between two numberings needs only their types and a slot number of one cannot
//! pass for a number of the other. A slot keeps its [`ids::SlotPlace`] in every numbering (the
//! `i`th card of a player's deck, the `k`th slot of the pool) and its order among the
//! others, so [`relayout::Relayout`] takes a game to another layout place by place and a
//! `Choice` over objects names the same object in each. The UI's protocol names an object
//! by its number among [`LargeSlot`]s whatever layout its game is in ([`SlotId::num`]). A
//! layout with other deck sizes is a new slot type and a new `impl Layout`.
//!
//! A game index names the same card in every layout ([`CardId::to`]). State records
//! store `L::Card`. A record outside the state, such as a [`chance::Random`] reveal, uses
//! the widest index ([`CardId::wide`]). [`GameTable`] can return the caller's index type
//! because a state exists only when that type can index its whole table.
//!
//! [`State::deal`] returns [`Misfit`] if the layout cannot hold a deck or the table.
//! [`State::try_relayout`] returns it if the target cannot hold a deck, token, list or
//! table. [`GameTable`] has no layout-specific capacity checks.
//!
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 122.2]: https://yawgatog.com/resources/magic-rules/#R1222
//! [CR 613.11]: https://yawgatog.com/resources/magic-rules/#R61311
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012

// Name every enum case so new vocabulary cannot silently use an old fallback. Check
// numeric conversions so changing layouts cannot silently discard bits or change a sign.
#![deny(
    clippy::wildcard_enum_match_arm,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]

pub mod abilities;
pub mod ante;
pub mod asking;
pub mod attractions;
mod before_cast;
pub mod bitboard;
pub mod board;
pub mod cause;
pub mod chance;
pub mod chosen;
pub mod command_zone;
pub mod copiable;
pub mod counters;
pub mod coverage;
pub mod decision;
pub mod definition;
pub mod derive;
pub mod edit;
pub mod effects;
pub mod elsewhere;
mod emblem;
pub mod event;
pub mod filter;
pub mod fired_together;
mod fit;
pub mod fixed;
pub mod format;
pub mod ids;
pub mod invariants;
mod knowledge;
pub mod last_known;
pub mod layout;
pub mod listener;
pub mod mana_memory;
pub mod memos;
pub mod mutate;
mod new;
mod object;
pub mod observation;
mod order;
pub mod payable;
mod pending;
pub mod phasing;
mod player;
mod player_counters;
mod player_marks;
mod player_set;
mod players;
pub mod profile;
pub mod protection;
pub mod query;
pub mod reference;
pub mod relayout;
pub mod repeats;
pub mod replacement;
pub mod rng;
pub mod rule_changes;
mod seating;
mod sideboard;
pub mod sorting;
mod stack;
pub mod stacks;
pub mod state;
pub mod static_ability;
pub mod store;
pub mod subgame;
pub mod subtypes;
pub mod table;
mod timestamps;
pub mod trackers;
mod turn;
mod unchanged;
pub mod zone;
pub use bitboard::Bitboard;
pub use fit::Misfit;
pub use ids::{CardId, CardIx, LargeCardIx, LargeSlot, Seat, Slot, SlotId, SlotPlace};
pub use layout::{Large, Layout, LifeNumber, Number, SignedNumber, Small, UnsignedNumber};
pub use observation::Observation;
pub use player_marks::{DayNight, DungeonPlace};
pub use player_set::PlayerSet;
pub use query::Copiable;
pub use state::{Attachment, State};
pub use table::GameTable;
pub use turn::plan::{CombatPosition, Placement, StepPosition, StepTarget, TurnChange};
pub use vellum_card::TurnPhase;
