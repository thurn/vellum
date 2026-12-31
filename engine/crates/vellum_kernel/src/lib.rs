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
//! What a card creates lives in a store: **Effects**, **Memos** or **Trackers**. What each one holds,
//! how its entries end and what a new kind of entry needs is in [`store_contract`].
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
pub mod store_contract;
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
