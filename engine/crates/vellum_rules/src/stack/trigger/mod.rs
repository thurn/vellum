//! Triggered abilities: matching events and state, and putting waiting triggers on the
//! stack in APNAP order (architecture §8.3).
//!
//! Implements: CR 107.3m, CR 603.2, CR 603.3, CR 603.4, CR 603.6a, CR 603.8, CR 603.10

use vellum_kernel::memos::ObjectMarks;
use vellum_kernel::stacks::{TokenMultiplicity as _, TriggerBatch as _};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityIx, CastingKind, FaceIx, Trigger, TriggerEvent, Words};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Event, EventKind, Listens, MatchedEvent};
use crate::state::TriggeredAbility;
use crate::state::{
    AbilityController, AbilityRef, ObjectRef, PendingTrigger, State, TriggerInfo, Zone, ZoneKey,
};
use crate::table::{Capability, GameTable};

mod acts;
mod attached;
mod attack;
mod attacked;
mod batches;
mod blocked;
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
mod entered;
mod exile_grants;
mod exiled;
mod exiled_plays;
mod exploits;
mod fires;
mod graveyard;
mod grown;
mod kept;
pub(crate) use kept::{keep_resolving_host, keep_resolving_object};
mod limits;
mod look_back;
mod mana;
pub(crate) use mana::queue_again;
mod other_zones;
mod paid_kinds;
mod permanents;
mod player_targeted;
mod secondary;
pub(crate) mod spell_targets;
mod state;
mod step;
mod subject;
mod tapping;
mod targeted;
mod times;
mod total_power;
mod unchosen;
mod waiting;
mod yours;
pub(crate) use yours::you_or_yours;
pub(crate) mod zone_batch;

pub(crate) use limits::{action_not_taken, took_action_once};

pub(crate) use acts::{
    ability_activated, act_resolved, championed, enlisted, expended, final_saga_chapter_resolved,
    mana_ability_activated, permanent_acted, player_acted, player_acted_amount, player_acted_on,
    tapped_for_mount, tapped_for_teamwork,
};
pub(crate) use batches::{dealt_excess, discard_batch, discard_batch_of_one};
pub(crate) use combat_batch::{CombatAmount, match_combat_damage_batch};
pub(crate) use control::match_control_changes;
pub(crate) use counters::{Placement, match_apart, match_batched_counters};
pub(crate) use craft::craft_materials;
pub(crate) use delayed::name_one_token;
pub(crate) use exiled_plays::played_exiled_with;
pub(crate) use exploits::exploited;
use fires::fires;
pub(crate) use grown::grown;
pub(crate) use look_back::match_look_back;
use look_back::{Departure, keep_last_known, look_back, look_back_kinds};
pub(crate) use mana::{mana_ability_resolved, tapped_for_mana};
pub(crate) use permanents::{attached, unattaching, untapped_together};
pub(crate) use secondary::{life_lost, life_lost_in_all};
pub(crate) use state::match_states;
pub(super) use step::begins;
pub(crate) use times::death_is_silent;
use times::times;
pub(crate) use times::{entry_is_silent, queue_room};
pub use waiting::next_to_stack;
pub use waiting::put_on_stack;
pub(crate) use waiting::{same_trigger_again, waiting_or_on_stack};
pub(crate) use zone_batch::{match_batched_entering, match_batched_graveyard};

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

/// The X of a triggered ability, captured as it triggered: an enters ability's X is its
/// spell's ([CR 107.3m]): "If an object's enters-the-battlefield triggered ability or replacement
/// effect refers to X, and the spell that became that object as it resolved had a value of X
/// chosen for any of its costs, the value of X for that ability is the same as the value of X
/// for that spell". A "becomes monstrous" ability's is the monstrosity's (see CR 701.37c), a "when
/// this is turned face up" ability's is the X chosen for that cost (see CR 702.168e), and a
/// "when you cycle" ability's is the X paid in the cycling cost (see CR 702.29c), and a
/// "when you cast this spell" ability's is the spell's own X (see CR 107.3i). That of an
/// ability whose target is compared with the number it carries, as "target permanent with mana
/// value X or less" of a reflexive ability is, is that number ([`bounds_by_carried`]). Zero for
/// any other. Its intervening "if" reads the same X as it triggers as its stack entry does as it
/// resolves, as ravenous's "if X is 5 or more" does.
///
/// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
#[inline]
pub(crate) fn trigger_x<L: Layout>(t: &GameTable, tr: &PendingTrigger<L>) -> L::Count {
    if vellum_kernel::Number::is_zero(tr.info.amount) {
        return tr.info.amount;
    }
    carried_x(t, tr)
}

/// [`trigger_x`] for a trigger that carries a nonzero amount, out of line: most triggers carry
/// none.
#[cold]
#[inline(never)]
fn carried_x<L: Layout>(t: &GameTable, tr: &PendingTrigger<L>) -> L::Count {
    let carries_x = (ability(t, &tr.of).trigger()).is_some_and(|trigger| {
        trigger.is_this(TriggerEvent::Enters)
            || trigger.is_this(TriggerEvent::EntersUntapped)
            || (matches!(
                trigger.event,
                TriggerEvent::EntersFrom(_) | TriggerEvent::EntersFromOrCastFrom(_)
            ) && matches!(trigger.subject, vellum_card::Subject::This))
            || trigger.is_this(TriggerEvent::BecomesMonstrous)
            || trigger.is_this(TriggerEvent::TurnedFaceUp)
            || trigger.event == TriggerEvent::Cycles
            || trigger.is_this(TriggerEvent::Casts)
    });
    if carries_x || bounds_by_carried(t, ability(t, &tr.of)) {
        tr.info.amount
    } else {
        <L::Count as vellum_kernel::Number>::ZERO
    }
}

/// Whether a target of `ability`, or of one of its modes, is compared with the number the ability
/// carries ([`vellum_card::Amount::Carried`], or the permanents counted as its source left,
/// [`vellum_card::Amount::WerePermanents`]), which the choice of targets reads as its X
/// (`casting::targets::amounts`).
fn bounds_by_carried(t: &GameTable, ability: &Ability) -> bool {
    if !t.can(Capability::BoundsTargets) {
        return false;
    }
    let modes = ability.modes().into_iter().flat_map(|modal| modal.modes);
    (ability.targets().iter())
        .chain(modes.flat_map(|mode| mode.targets))
        .any(|spec| {
            matches!(
                spec.filter.reads_amount(),
                Some(vellum_card::Amount::Carried | vellum_card::Amount::WerePermanents(_))
            )
        })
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
        if let TriggerEvent::PlayerAttacks(declared) = trigger.event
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

/// Whether the intervening "if" of `pending`, which triggered on `e`, holds. Has it carry what its
/// ability names of the event: the attackers declared, which the condition may ask about, or what
/// became attached, or the kind of counter put.
#[inline]
fn holds_carrying<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<bool, Full> {
    if let TriggerEvent::PlayerAttacks(declared) = trigger.event {
        return attack::holds_of_attackers(s, t, (trigger, declared), pending, e, words);
    }
    let a = ability(t, &pending.of);
    let holds = crate::interpret::condition_holds_through(s, t, pending, a, words);
    if holds {
        if let TriggerEvent::BecomesAttached { .. } = trigger.event {
            permanents::carry_attachment(s, pending, e)?;
        } else if matches!(
            trigger.event,
            TriggerEvent::CombatDamageBatch | TriggerEvent::CombatDamageBatchOrBattle
        ) {
            attack::carry_dealers(s, t, trigger, pending, e, words)?;
        } else if t.can(Capability::NamesAttacked) && trigger.records_defending_player() {
            attacked::carry(s, a, pending)?;
        } else if trigger.batched {
            if trigger.event.is_discard() {
                batches::carry_discarded(s, t, trigger, pending, e, words)?;
            } else {
                counters::carry_kind(s, a, pending, e)?;
            }
        } else if trigger.names_dealer() {
            damage::carry_dealer(s, a, pending, e)?;
        } else if trigger.reads_targets_of_a_cast() {
            spell_targets::carry(s, a, pending)?;
        } else if trigger.event == TriggerEvent::BlocksOrBecomesBlockedOnce {
            blocked::carry_opposing(s, t, trigger, pending, e, words)?;
        } else if let TriggerEvent::BlocksOrBecomesBlocked { .. } = trigger.event {
            blocked::carry_subject(s, a, pending, e)?;
        }
    }
    Ok(holds)
}

/// Matches and queues the occurrences of a trigger for a single object or event.
/// A grant supplies its own word map.
pub(super) fn fire_through<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<(), Full> {
    fire_granted(s, t, trigger, of, e, words, None)
}

/// [`fire_through`] for an ability that names `granter`, the permanent that granted it
/// ([`vellum_card::Objects::Granter`]), which the trigger keeps as its object.
pub(super) fn fire_granted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    mut of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
    granter: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    if let &MatchedEvent::Attack { player, attackers } = e
        && attack::each_attacker(trigger)
        && attackers.sole().is_none()
    {
        return attack::fire_each(s, t, trigger, of, (player, attackers), words, granter);
    }
    if let &MatchedEvent::Tokens { controller, tokens } = e
        && trigger.event == TriggerEvent::CreatesTokenEach
        && tokens.sole().is_none()
    {
        return batches::fire_each_token(s, t, trigger, of, (controller, tokens), words, granter);
    }
    if let Some(info) = fires(s, t, trigger, &mut of, e, words)?
        && !times::entering_is_silent(s, t, trigger, &of, e)
    {
        fire_matched(s, t, trigger, of, e, info, words, granter)?;
    }
    Ok(())
}

/// Finishes queueing a trigger whose event matched with `info`, applying first-time and
/// once-each-turn limits, intervening "if", carrying, and additional trigger effects.
#[allow(
    clippy::too_many_arguments,
    reason = "trigger matching state and context"
)]
pub(super) fn fire_matched<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    mut of: AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    mut info: TriggerInfo<L>,
    words: Option<Words>,
    granter: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    {
        info.object = spell_targets::triggered_object(s, t, trigger, &of, granter.or(info.object));
        times::note_entering(t, &mut of, trigger, e);
        let mut pending = PendingTrigger {
            of,
            info,
            words: None,
            batch: Default::default(),
        };
        if L::Multiplicity::SUPPORTED
            && let Some(share) = batches::token_share(s, e, pending.info.amount)
        {
            pending.info.amount = share;
        }
        let a = ability(t, &of);
        // "For the first time each turn", decided before the intervening "if", and triggering
        // once however many occurrences the event holds.
        let first = t.can(Capability::AbilityUsedThisTurn)
            && a.limit() == crate::card::Limit::FirstTimeEachTurn;
        if first && !limits::first_time(s, t, &of, e)? {
            return Ok(());
        }
        // "Do this only once each turn": not once its controller has taken the action.
        if t.can(Capability::AbilityUsedThisTurn)
            && a.limit() == crate::card::Limit::DoOnceEachTurn
            && !limits::action_not_taken(s, &of)
        {
            return Ok(());
        }
        let token_each =
            (trigger.event == TriggerEvent::CreatesTokenEach).then(|| pending.info.amount.to_u64());
        if token_each.is_some() {
            pending.info.amount = L::Count::ZERO;
        }
        if holds_carrying(s, t, trigger, &mut pending, e, words)? {
            // "This ability triggers only once each turn", or twice: once it has triggered so
            // often this turn, no later event, no further occurrence in this one and no
            // additional time another effect gives it (see CR 603.2d) triggers it.
            let limited = t.can(Capability::AbilityUsedThisTurn)
                && (a.limit().most_triggers().is_some() || a.limit() == crate::card::Limit::Once);
            let again = times::additional(s, t, &of, || times::Caused::by(s, trigger, e));
            if L::Batch::SUPPORTED && t.batches() {
                let Some(mut batch) = times::batch(s, t, trigger, of.source, e) else {
                    return Ok(());
                };
                if let Some(each) = token_each {
                    let Some(scaled) = batches::for_each_token(s, of.source, batch, each) else {
                        return Ok(());
                    };
                    batch = scaled;
                }
                pending.batch = batch;
                let rounds = if limited {
                    within_limit(s, t, &mut pending, a.limit(), again + 1)?
                } else {
                    if first {
                        pending.batch = times::once_each_turn(s, of.source, pending.batch);
                    }
                    again + 1
                };
                if rounds == 0 {
                    return Ok(());
                }
                if let Some(words) = words {
                    pending.words = Some(s.capture_ability_words(words)?);
                }
                let merge_alike = !super::batch::ability_mutates_self(a);
                for _ in 0..rounds {
                    s.queue_trigger_coalescing(pending, merge_alike)?;
                }
            } else {
                let mut times = token_each.unwrap_or_else(|| u64::from(times(s, t, trigger, e)));
                if first {
                    times = times.min(1);
                }
                times *= again + 1;
                if limited && times != 0 {
                    times = within_limit(s, t, &mut pending, a.limit(), times)?;
                }
                if let Some(words) = words
                    && times != 0
                {
                    pending.words = Some(s.capture_ability_words(words)?);
                }
                for _ in 0..times {
                    queue(s, t, pending)?;
                }
            }
        }
    }
    Ok(())
}

/// Records a triggered ability, if its intervening "if" holds now ([CR 603.4]): "When the trigger
/// event occurs, the ability checks whether the stated condition is true. The ability triggers only
/// if it is; otherwise it does nothing." It triggers as many times as the effects in force say
/// ([`times::additional`]). An ability that triggers only once each turn, or says "Do this only
/// once each turn", is also held to its limit ([`within_limit`]), as every dies, leaves and
/// sacrifice trigger is matched before the event and comes here.
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
#[inline]
pub(crate) fn enqueue<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: PendingTrigger<L>,
) -> Result<(), Full> {
    enqueue_caused(s, t, pending, times::Caused::Otherwise)
}

/// [`enqueue`] for an ability that `caused` made trigger, which an effect that has it trigger
/// an additional time may ask.
fn enqueue_caused<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    mut pending: PendingTrigger<L>,
    caused: times::Caused<L>,
) -> Result<(), Full> {
    let a = ability(t, &pending.of);
    if !crate::interpret::condition_holds(s, t, &pending, a) {
        return Ok(());
    }
    let mut times = times::additional(s, t, &pending.of, || caused) + 1;
    if t.can(Capability::AbilityUsedThisTurn) && a.limit() != crate::card::Limit::None {
        times = within_limit(s, t, &mut pending, a.limit(), times)?;
    }
    for _ in 0..times {
        queue(s, t, pending)?;
    }
    Ok(())
}

/// [`enqueue`] for an ability that a player drawing a card made trigger
/// ([`vellum_card::TriggerCause::CardDrawn`]).
pub(crate) fn enqueue_drawn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: PendingTrigger<L>,
) -> Result<(), Full> {
    enqueue_caused(s, t, pending, times::Caused::Drew)
}

/// [`enqueue`] for a delayed triggered ability, or a reflexive one, which follows the same rules (see
/// CR 603.12): no permanent has it, so nothing makes "a triggered ability of" one trigger again.
pub(crate) fn enqueue_reflexive<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: PendingTrigger<L>,
) -> Result<(), Full> {
    if !crate::interpret::condition_holds(s, t, &pending, ability(t, &pending.of)) {
        return Ok(());
    }
    queue(s, t, pending)
}

/// How many of the `times` that the ability `pending` is of would trigger it still may this turn
/// under its `limit`, recording them if it "triggers only once each turn" or twice, and then
/// cutting its batch to one trigger for each member of its source's stack, however many
/// permanents left at once.
#[cold]
#[inline(never)]
fn within_limit<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    pending: &mut PendingTrigger<L>,
    limit: crate::card::Limit,
    times: u64,
) -> Result<u64, Full> {
    if let Some(most) = limit.most_triggers() {
        return if L::Batch::SUPPORTED && t.batches() {
            limits::claim_batch(s, t, &pending.of, most, (&mut pending.batch, times))
        } else {
            limits::claim(s, t, &pending.of, most, times)
        };
    }
    if limit == crate::card::Limit::Once {
        return if L::Batch::SUPPORTED && t.batches() {
            limits::claim_once_batch(s, &pending.of, (&mut pending.batch, times))
        } else {
            limits::claim_once(s, &pending.of, times)
        };
    }
    let refused =
        limit == crate::card::Limit::DoOnceEachTurn && !limits::action_not_taken(s, &pending.of);
    Ok(if refused { 0 } else { times })
}

/// Queues a triggered ability waiting for the stack (see CR 603.3). In a game whose table has no
/// batches ([`GameTable::without_batches`]), each trigger waits apart even where the layout could
/// merge identical ones, so that the game asks the same questions in both layouts.
#[inline]
pub(crate) fn queue<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    mut pending: PendingTrigger<L>,
) -> Result<(), Full> {
    if t.can(Capability::CountsResolutions)
        && let Some(source) = pending.of.source
        && ability(t, &pending.of).counts_resolutions()
    {
        pending.info.amount = s.resolutions(source.slot, pending.of.ability.number());
    }
    if L::Batch::SUPPORTED && !t.batches() {
        return s.queue_trigger_apart(pending);
    }
    s.queue_trigger(pending)
}

/// Whether a cost of `kind` was paid for a permanent's spell, for an ability of the permanent. The
/// permanent remembers it from the moment it enters and never otherwise while it stays. Once it has
/// left, its last-known row says it, in a game with an ability that asks as it resolves (see
/// [CR 608.2h]): "the effect uses the object's last known information." Without a row, only an
/// intervening "if" asks (see CR 603.4), and the ability triggered only if the cost was paid.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(crate) fn entered_with<L: Layout>(
    s: &State<L>,
    tr: &PendingTrigger<L>,
    kind: CastingKind,
) -> bool {
    match tr.of.source {
        Some(r) if s.is_current(r) => s.paid(r.slot, kind),
        Some(r) => s.last_known(r).is_none_or(|row| row.paid(kind)),
        None => true,
    }
}
