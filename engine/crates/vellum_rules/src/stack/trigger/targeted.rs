//! Whether a trigger on becoming a target fires on one targeting ([`targeted`]).
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_card::Filter;
use vellum_kernel::Number as _;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::listener::TargetedTrigger;

use super::subject::MatchSubject;
use crate::card::{Trigger, Words};
use crate::departed::departed_matches;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::TriggeredAbility;
use crate::state::{AbilityRef, ObjectRef, StackEntry, StackItem, State, TriggerInfo, Zone};
use crate::table::GameTable;

/// The targeting one trigger is asked about: the trigger, its source `this` and controller
/// `you`, and the event.
pub(super) struct Targeting<'a, L: Layout> {
    pub s: &'a State<L>,
    pub t: &'a GameTable,
    pub trigger: &'a Trigger,
    pub this: Option<L::Slot>,
    pub you: Seat,
    pub object: ObjectRef<L>,
    pub controller: Seat,
    pub spell: Option<ObjectRef<L>>,
    pub place: L::Index,
}

/// What a trigger of this `kind` fires with, if it fires.
pub(super) fn targeted<L: Layout>(
    aimed: &Targeting<'_, L>,
    kind: TargetedTrigger,
    of: &AbilityRef<L, TriggeredAbility>,
    subject: &MatchSubject<'_, L>,
    whose: &dyn Fn(Seat) -> bool,
    words: &dyn Fn() -> Words,
) -> Option<TriggerInfo<L>> {
    let &Targeting {
        s,
        t,
        trigger,
        this,
        you,
        object,
        controller,
        spell,
        place,
    } = aimed;
    let info = |object: Option<ObjectRef<L>>, player: Seat, amount: L::Count| {
        TriggerInfo::new(object, player, amount)
    };
    if let Some(slot) = this
        && crate::continuous::rule_change::ward_never_triggers(s, t, slot)
        && super::ability(t, of).ward_cost().is_some()
    {
        return None;
    }
    // See CR 109.2: "If a spell or ability uses a description of an object that
    // includes a card type or subtype, but doesn't refer to a specific zone or include
    // the word 'card,' 'spell,' 'source,' or 'scheme,' it means a permanent of that
    // card type or subtype on the battlefield." A targeted card in another zone, such
    // as a graveyard, is not a permanent on the battlefield. A spell is only what a
    // trigger that says "spell" names.
    let named = match s.object(object.slot).zone() {
        Zone::Battlefield => true,
        Zone::Stack => trigger.subject.names_spells(),
        Zone::Library
        | Zone::Hand
        | Zone::Graveyard
        | Zone::Exile
        | Zone::Command
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Outside
        | Zone::Ante => false,
    };
    // An "or you" trigger is matched against all the targets together ([`super::yours`]).
    if trigger.or_you || !named || !whose(controller) || !subject.matches(object, words) {
        return None;
    }
    let zero = L::Count::ZERO;
    match (kind, spell) {
        (
            TargetedTrigger::BecomesTargetOfSpell
            | TargetedTrigger::BecomesTargetOfSpellPermanent
            | TargetedTrigger::BecomesTargetOfSpellOf(_)
            | TargetedTrigger::BecomesTargetOfSpellPermanentOf(_),
            None,
        )
        | (
            TargetedTrigger::BecomesTargetOfBackupAbility
            | TargetedTrigger::BecomesTargetOfAbilityOf(_)
            | TargetedTrigger::AbilityTargetingOnly
            | TargetedTrigger::PlayerOrPermanentOfAbility,
            Some(_),
        ) => None,
        (TargetedTrigger::BecomesTargetOfAbilityOf(filter), None) => {
            ability_source_matches(s, t, place, filter, you, &words())
                .then(|| info(Some(object), controller, zero))
        }
        (
            TargetedTrigger::BecomesTargetOfSpellOf(filter)
            | TargetedTrigger::BecomesTargetOfSpellPermanentOf(filter),
            Some(spell),
        ) if !filter.matches(s, t, spell.slot, you, &words()) => None,
        (TargetedTrigger::BecomesTarget, _)
        | (TargetedTrigger::PlayerOrPermanentOfAbility, None)
        | (
            TargetedTrigger::BecomesTargetOfSpellPermanent
            | TargetedTrigger::BecomesTargetOfSpellPermanentOf(_),
            Some(_),
        ) => Some(info(Some(object), controller, zero)),
        (_, Some(spell)) => Some(info(Some(spell), controller, zero)),
        (TargetedTrigger::BecomesTargetOfBackupAbility, None) if !is_backup(s, t, place) => None,
        // "One or more" of the targets together, as `yours` matches them.
        (TargetedTrigger::BecomeTargetOfActivatedAbility, _) => None,
        // An ability is no object: the trigger records its place on the stack.
        (TargetedTrigger::BecomesTargetOfSpellOrAbility, None) => {
            Some(info(None, controller, zero).with_stack_entry(place.into()))
        }
        (TargetedTrigger::AbilityTargetingOnly, None) if !targets_only(s, place, object) => None,
        // It records the ability's source too, by which one that has been countered is
        // still copied ([`State::departed_ability`]).
        (
            TargetedTrigger::BecomesTargetOfBackupAbility | TargetedTrigger::AbilityTargetingOnly,
            None,
        ) => {
            let place: usize = place.into();
            let source = (s.stack().get(place)).and_then(StackEntry::source);
            Some(info(source, controller, zero).with_stack_entry(place))
        }
    }
}

/// Whether every target of the stack entry at `place` is `object` (see [CR 115.9c]): "An object that
/// looks for a “[spell or ability] that targets only [something]” checks the number of different
/// objects or players that were chosen as targets of that spell or ability". The one object may be
/// several of the targets.
///
/// [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
#[cold]
#[inline(never)]
fn targets_only<L: Layout>(s: &State<L>, place: L::Index, object: ObjectRef<L>) -> bool {
    let place: usize = place.into();
    (s.stack().get(place)).is_some_and(|entry| {
        (entry.targets.iter()).all(|target| Some(object) == target.as_object())
    })
}

/// Whether the stack entry at `place` is a backup ability ([`vellum_card::Ability::as_backup`]).
#[cold]
#[inline(never)]
fn is_backup<L: Layout>(s: &State<L>, t: &GameTable, place: L::Index) -> bool {
    let place: usize = place.into();
    (s.stack().get(place)).is_some_and(|entry| {
        matches!(entry.item, StackItem::Triggered { ref of, .. }
            if super::ability(t, of).as_backup().is_some())
    })
}

/// Whether the ability at `place` on the stack has a source that `filter` accepts, for a
/// trigger on becoming its target (see [CR 603.2]): "Whenever a game event or game state
/// matches a triggered ability’s trigger event, that ability automatically triggers." A source
/// that has left, as one destroyed before the ability's target is changed has, is asked as it last
/// existed (see [CR 113.7a]): "Once activated or triggered, an ability exists on the stack
/// independently of its source." A game with such a trigger keeps the row
/// ([`crate::table::Capability::ReadsSourceStats`]).
///
/// [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
#[cold]
#[inline(never)]
fn ability_source_matches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    place: L::Index,
    filter: &Filter,
    you: Seat,
    words: &Words,
) -> bool {
    let place: usize = place.into();
    let source = (s.stack().get(place)).and_then(StackEntry::source);
    source.is_some_and(|source| {
        if s.is_current(source) {
            return filter.matches(s, t, source.slot, you, words);
        }
        s.last_known(source)
            .is_some_and(|row| departed_matches(s, t, *filter, (source.slot, row), you, words))
    })
}
