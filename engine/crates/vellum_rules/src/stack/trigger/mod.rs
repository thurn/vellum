//! Triggered abilities: matching events and state, and putting waiting triggers on the
//! stack in APNAP order (architecture §8.3).
//!
//! Implements: CR 107.3m, CR 603.2, CR 603.3, CR 603.4, CR 603.6a, CR 603.8, CR 603.10

use vellum_kernel::memos::ObjectMarks;
use vellum_kernel::stacks::TokenMultiplicity as _;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityIx, FaceIx, Trigger, TriggerEvent, Words};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Event, EventKind, Listens, MatchedEvent};
use crate::state::TriggeredAbility;
use crate::state::{
    AbilityController, AbilityRef, PendingTrigger, State, TriggerInfo, Zone, ZoneKey,
};
use crate::table::{Capability, GameTable};

mod acts;
mod attached;
mod attack;
mod attacked;
mod batches;
mod blocked;
mod carried;
mod cast_number;
mod caused;
mod combat_batch;
mod control;
mod counters;
mod craft;
pub(crate) mod damage;
mod delayed;
pub(crate) mod destroyed;
mod doors;
mod draw;
mod enqueue;
mod entered;
pub(crate) mod exile_grants;
mod exiled;
mod exiled_plays;
mod exploits;
mod fires;
mod firing;
mod graveyard;
mod grown;
mod kept;
pub(crate) use kept::{keep_phasing, keep_resolving_host, keep_resolving_object};
mod limits;
mod look_back;
mod mana;
mod milled;
pub(crate) use mana::queue_again;
mod other_zones;
mod paid_from;
mod paid_kinds;
mod permanents;
mod player_targeted;
pub(crate) mod put_by;
mod secondary;
pub(crate) mod spell_targets;
mod state;
mod step;
mod subject;
mod tapping;
mod targeted;
mod times;
pub(crate) mod together;
mod total_power;
mod unchosen;
pub(crate) mod voted;
mod waiting;
mod yours;
pub(crate) use milled::milled;
pub(crate) use yours::you_or_yours;
pub(crate) mod zone_batch;

pub(crate) use limits::{action_not_taken, took_action_once};

pub(crate) use acts::{
    ability_activated, act_resolved, championed, enlisted, expended, final_saga_chapter_resolved,
    mana_ability_activated, permanent_acted, player_acted, player_acted_amount, player_acted_on,
    randomized, rolled, sticker_placed, tapped_for_mount, tapped_for_teamwork,
    x_mana_ability_activated,
};
pub(crate) use batches::{damage_prevented, dealt_excess, discard_batch, discard_batch_of_one};
pub(crate) use carried::trigger_x;
pub(crate) use combat_batch::*;
pub(crate) use control::match_control_changes;
pub(crate) use counters::{Placement, match_apart, match_batched_counters};
pub(crate) use craft::craft_materials;
pub(crate) use delayed::{dealt_damage_by, name_one_token};
pub(crate) use enqueue::{enqueue, enqueue_drawn, enqueue_reflexive, queue};
use enqueue::{enqueue_caused, note_resolutions, within_limit};
pub(crate) use exiled::{cards_of, match_exiled_from_hand_or_by, match_exiled_from_library};
pub(crate) use exiled_plays::{
    forget_departed_permitters, hears_plays, played_exiled_with, played_this_way, played_under,
    triggers_this_way,
};
pub(crate) use exploits::exploited;
use fires::fires;
use firing::{fire_granted, fire_matched, fire_through};
pub(crate) use grown::grown;
pub(crate) use look_back::match_look_back;
use look_back::{Departure, keep_last_known, look_back, look_back_kinds};
pub(crate) use mana::{mana_ability_resolved, tapped_for_mana};
pub(crate) use paid_from::{paid_from, watches_activation_mana};
pub(crate) use permanents::{attached, unattaching, untapped_together};
pub(crate) use secondary::{life_lost, life_lost_to_effect};
pub(crate) use state::match_states;
pub(super) use step::begins;
pub(crate) use times::death_is_silent;
use times::times;
pub(crate) use times::{entry_is_silent, queue_room};
pub use waiting::next_to_stack;
pub use waiting::put_on_stack;
pub(crate) use waiting::{same_trigger_again, waiting_or_on_stack};
pub(crate) use zone_batch::{
    hears_entries_together, match_batched_entering, match_batched_graveyard,
};

/// The triggered ability a waiting trigger or stack entry names: one of its face's own, or one
/// of its grants that a copy exception gives ([`Copiable::given_abilities`]).
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads a triggered ability by the card and face its trigger recorded"
)]
pub(crate) fn ability<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
) -> &'static Ability {
    of.ability.of_face(t.def(of.card).face(of.face))
}

/// The triggered ability `ability` of the face `face` of `card`, as the permanent in `slot`
/// has it now. Its controller comes from the layer results (see [CR 110.2]):
/// "Every permanent has a controller."
///
/// [CR 110.2]: https://yawgatog.com/resources/magic-rules/#R1102
#[inline]
fn of_permanent<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    card: L::Card,
    face: FaceIx,
    ability: TriggeredAbility,
) -> AbilityRef<L, TriggeredAbility> {
    AbilityRef {
        source: Some(s.object_ref(slot)),
        card,
        face,
        ability,
        controller: s.derived(slot).controller.into(),
    }
}

/// The players who control the triggered abilities of the object in `slot`, outside the
/// battlefield, that work where it is ([`away`]): its controller or owner, or for an unclaimed
/// card in a shared graveyard or library, every player. Such a card has no owner and is
/// in each player's graveyard or library (the shared-deck format: "Anything referring to
/// 'your' graveyard or library is referencing the shared zone"), so its ability is matched
/// once for each player, with that player as its controller and its "you". The rule for a
/// card with no owner is the format's (see [CR 113.8]): "The controller of a triggered ability
/// on the stack ... is the player who controlled the ability's source when it triggered, or,
/// if it had no controller, the player who owned the ability's source when it triggered."
///
/// [CR 113.8]: https://yawgatog.com/resources/magic-rules/#R1138
#[inline]
pub(crate) fn away_controllers<L: Layout>(s: &State<L>, slot: L::Slot) -> PlayerSet {
    s.controller_or_owner(slot)
        .map_or_else(|| s.players(), PlayerSet::only)
}

/// The objects outside the battlefield with a triggered ability that works where they are: the
/// cards in a graveyard, in exile, in the command zone or on the stack whose card the game's table says has one for
/// that zone ([`GameTable::works_away`]). A game none of whose cards has such an ability reads
/// nothing ([`GameTable::zones_away`]), and a game with one reads the zones' membership, which the
/// zone move keeps, and the table, so the state keeps no set of its own.
///
/// see [CR 113.6b](https://yawgatog.com/resources/magic-rules/#R1136b): "An ability that states which
/// zones it functions in functions only from those zones."
pub(crate) fn away<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let zones = t.zones_away();
    if zones.is_empty() {
        return Bitboard::EMPTY;
    }
    let mut candidates = Bitboard::EMPTY;
    for zone in zones.iter() {
        candidates |= match zone {
            Zone::Stack => s.zone(ZoneKey::Stack),
            // The command zone keeps its own set, not one for each owner.
            Zone::Command => s.in_zone(Zone::Command),
            zone @ (Zone::Library
            | Zone::Hand
            | Zone::Battlefield
            | Zone::Graveyard
            | Zone::Exile
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante) => s
                .players()
                .in_seat_order()
                .fold(Bitboard::EMPTY, |all, p| all | s.zone(ZoneKey::Of(p, zone))),
        };
    }
    // A card in exile that an effect gave suspend has its triggered abilities there.
    let suspended = if t.can(Capability::GivesSuspend) {
        s.marked(ObjectMarks::SUSPEND)
    } else {
        Bitboard::EMPTY
    };
    let given = suspended | exile_grants::holders(s, t);
    candidates.filter(|slot| {
        let (card, _) = s.definition(slot).record(t);
        t.works_away(card).contains(s.object(slot).zone()) || given.contains(slot)
    })
}

/// Matches an event against listeners on the battlefield, in other zones ([`away`]), and on
/// emblems (see [CR 114.4]: "Abilities of emblems function in the command zone"), then checks
/// the delayed triggers waiting for a step or for another event. For entries ([CR 603.6a]): "all permanents on the
/// battlefield (including the newcomers) are checked for any enters-the-battlefield triggers".
///
/// [`GameTable::listeners`] indexes triggers by event kind. With no listeners for that kind,
/// the whole check is an AND ([`GameTable::listens_any`]).
///
/// [CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032): "Whenever a game event or game
/// state matches a triggered ability's trigger event, that ability automatically triggers."
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
/// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
pub fn match_event<L: Layout>(s: &mut State<L>, t: &GameTable, e: &Event<L>) -> Result<(), Full> {
    let Some(matched) = e.matched() else {
        // A tap, an untap, a life gain, counters put, a die roll or a coin flip, which few games
        // listen for.
        if t.listens_anywhere().intersects(Listens::SECONDARY) {
            secondary::secondary(s, t, e)?;
        }
        return Ok(());
    };
    let k = matched.kind();
    let heard = t.listens_anywhere();
    // Tokens of a stack that each dealt another amount of damage are matched apart.
    if L::Multiplicity::SUPPORTED
        && let Some(parts) = damage::uneven(s, &matched)
    {
        return damage::match_apart(s, t, e, &parts);
    }
    if heard.hears(k) {
        match_kind(s, t, &matched)?;
    }
    // One test for the events also matched as another kind, which few games listen for.
    if heard.intersects(ALSO_MATCHED) {
        match_also(s, t, e, k, heard)?;
    }
    // A delayed ability waits in the state for its event (see CR 603.7), which with none waiting
    // costs one length test. A game with one that waits for a card in a graveyard hears those.
    if !s.delayed().is_empty() && (k != EventKind::PutIntoGraveyard || heard.hears(k)) {
        match_delayed_event(s, t, &matched)?;
    }
    Ok(())
}

/// Matches `e`, an event the rules build themselves rather than classify from an [`Event`]
/// (the life gain events of a token stack's lifelink, or the copies of a batched stack
/// entry), as [`match_event`] matches the events it classifies, for the listeners of its kind
/// and the delayed triggers waiting.
#[cold]
#[inline(never)]
pub(crate) fn match_built<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    if t.listens_anywhere().hears(e.kind()) {
        match_kind(s, t, e)?;
    }
    if !s.delayed().is_empty() {
        match_delayed_event(s, t, e)?;
    }
    Ok(())
}

/// Out of line: matches delayed triggers waiting in the state for `e`.
#[cold]
#[inline(never)]
fn match_delayed_event<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    if let &MatchedEvent::Step { step, active } = e {
        super::delayed_triggers::fire_step(s, t, step, active)
    } else {
        delayed::match_delayed(s, t, e, &|_| true)
    }
}

/// The kinds an event is also matched as, besides its own: a card put into a graveyard, for
/// a discard, damage seen from its recipient, for damage, a spell cast or copied, for a
/// cast, an entry, for a transform, and an attachment's arrival, for its entry.
const ALSO_MATCHED: Listens = Listens::event(EventKind::PutIntoGraveyard)
    .union(Listens::event(EventKind::DealtDamage))
    .union(Listens::event(EventKind::SpellCopied))
    .union(Listens::event(EventKind::Played))
    .union(Listens::event(EventKind::Transformed))
    .union(Listens::event(EventKind::BecomesAttached));

/// [`match_event`] for an event that is also of another kind: out of line, since only a game
/// with an ability that triggers on a card put into a graveyard, on being dealt damage or on a
/// spell cast or copied looks.
#[cold]
#[inline(never)]
fn match_also<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &Event<L>,
    k: EventKind,
    heard: Listens,
) -> Result<(), Full> {
    // A card discarded into a graveyard is put into it too (see CR 701.9a): "To discard a
    // card, move it from its owner's hand to that player's graveyard."
    if heard.hears(EventKind::PutIntoGraveyard)
        && k == EventKind::Discard
        && let Some(put_into) = e.as_put_into_graveyard()
    {
        match_kind(s, t, &put_into)?;
        match_delayed_event(s, t, &put_into)?;
    }
    // A damage event is also the recipient's: "whenever this creature is dealt damage".
    if heard.hears(EventKind::DealtDamage) && k == EventKind::Damage {
        damage::dealt_damage(s, t, e)?;
    }
    // A spell cast is also a spell cast or copied: "whenever you cast or copy".
    if heard.hears(EventKind::SpellCopied)
        && k == EventKind::Cast
        && let Some(cast_or_copy) = e.as_cast_or_copy()
    {
        match_kind(s, t, &cast_or_copy)?;
    }
    // A spell cast or a land played is also a card played: "whenever you play a land from exile
    // or cast a spell from exile".
    if heard.hears(EventKind::Played)
        && let Some(played) = e.as_played()
    {
        match_kind(s, t, &played)?;
        // "Until end of turn, whenever you play a land or cast a spell this way."
        match_delayed_event(s, t, &played)?;
    }
    // An Aura or Equipment that enters attached becomes attached as it enters.
    if heard.hears(EventKind::BecomesAttached)
        && k == EventKind::Enters
        && let &Event::ZoneChange { object, .. } = e
    {
        permanents::entered_attached(s, t, object.slot)?;
    }
    // See CR 701.27a. "To transform a permanent, turn it over so that its other face
    // is up." It stays on the battlefield. Of the abilities indexed under entries,
    // only "enters or transforms into" also listens for a transform.
    if heard.hears(EventKind::Transformed)
        && k == EventKind::Transformed
        && let Some(transformed) = e.matched()
    {
        visit_kind(s, t, EventKind::Enters, &mut |s, trigger, of, words| {
            if trigger.event == TriggerEvent::EntersOrTransformsInto {
                fire_through(s, t, trigger, of, &transformed, words)?;
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// Matches `e` as an event of its [`MatchedEvent::kind`], which some ability of the game listens
/// to, against the listeners on the battlefield, in other zones, on emblems and on designations.
#[inline]
pub(super) fn match_kind<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &MatchedEvent<L>,
) -> Result<(), Full> {
    visit_kind_for(s, t, e.kind(), Some(e), |s, trigger, of, words| {
        // "Attacks a player alone" counts each attacked player's attackers apart (see CR 506.6).
        if let TriggerEvent::PlayerAttacks(declared) | TriggerEvent::AttacksWith(declared) =
            trigger.event
            && declared.per_defender()
            && let &MatchedEvent::Attack { player, attackers } = e
        {
            return attack::fire_each_defender(
                s,
                t,
                (trigger, declared),
                of,
                (player, attackers),
                words,
            );
        }
        fire_through(s, t, trigger, of, e, words)
    })
}

/// Visits the listeners of one event kind, including distinct instances of a granted ability.
/// Compiled once for each layout, for the events matched less often than [`match_kind`]'s.
#[inline(never)]
fn visit_kind<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    visit: other_zones::Visit<'_, L>,
) -> Result<(), Full> {
    visit_kind_for(s, t, k, None, visit)
}

/// [`visit_kind`] of the event `e`, if there is one to match: a granted attack trigger that
/// names what granted it is matched against it here rather than visited, so that each grant
/// keeps its own granter ([`other_zones::match_granted`]).
#[inline]
fn visit_kind_for<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    e: Option<&MatchedEvent<L>>,
    mut visit: impl FnMut(
        &mut State<L>,
        &Trigger,
        AbilityRef<L, TriggeredAbility>,
        Option<Words>,
    ) -> Result<(), Full>,
) -> Result<(), Full> {
    let mask = Listens::event(k);
    // Only permanents can have changed what listens while the layer results are stale.
    let listening = s.listening().map_or(t.listens_any(), |listening| {
        debug_assert_eq!(
            listening,
            layers::listening(s, t, s.layer_results()).0,
            "the battlefield's listeners, as the layer results found them"
        );
        listening
    });
    if listening.intersects(mask) {
        for i in 0..s.battlefield().len() {
            let slot = s.battlefield()[i];
            let what = s.definition(slot);
            if !what.may_listen(t).intersects(mask) {
                continue;
            }
            let (card, face) = what.record(t);
            let of = of_permanent(s, slot, card, face, TriggeredAbility::default());
            for l in t.listeners(card, face, k) {
                // see CR 613.1f: a permanent that lost the ability has no trigger to match.
                if s.has_ability(slot, l.ability) {
                    let ability = TriggeredAbility::own(l.ability);
                    visit(s, l.trigger, AbilityRef { ability, ..of }, None)?;
                }
            }
        }
    }
    // The table counts the kinds that copy exceptions' triggered abilities and granted
    // triggered abilities listen to among those that work away from a face of the
    // battlefield's definitions. The granted ones are not among what the layer results say
    // the battlefield listens to, which the layers would pay for in every game.
    if t.listens_away().intersects(mask) {
        other_zones::match_away(s, t, k, &mut visit)?;
        if t.can(Capability::GivesTriggers) || t.can(Capability::Merges) {
            other_zones::match_given(s, t, k, &mut visit)?;
        }
        if other_zones::may_match_granted(s, t, mask) {
            other_zones::match_granted(s, t, k, e, &mut visit)?;
        }
    }
    // Triggers wait in the order found, which the queue of them keeps: by seat.
    for player in s.players().in_seat_order() {
        for index in 0..s.player(player).emblems().len() {
            other_zones::visit_emblem(s, t, k, player, index, &mut visit)?;
        }
    }
    // The abilities of each designation a player holds, which its holder controls (see
    // CR 726.2): "These triggered abilities have no source and are controlled by the player
    // who was the monarch at the time the abilities triggered."
    if t.can(Capability::PlayerMarks) {
        other_zones::visit_designations(s, t, k, &mut visit)?;
    }
    Ok(())
}

pub(crate) use paid_kinds::entered_with;
