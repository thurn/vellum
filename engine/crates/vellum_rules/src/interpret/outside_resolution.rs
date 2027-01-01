//! Reads conditions, amounts and objects of an ability that is not resolving: a static ability's "as
//! long as", an intervening "if" as its ability triggers, or what a cost or an entry counts.
//!
//! Implements: none. Reads the expressions of abilities for the rules that ask.

use vellum_card::{Amount, Condition, Objects, Players};
use vellum_kernel::chosen::ChosenValue;

use super::scene::{Registers, Scene};
use super::without_a_scene;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Ability, FaceAbility, FaceIx, ObjectAbility, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityRef, PendingTrigger, State, Target, TriggerInfo, TriggeredAbility};
use crate::table::GameTable;

/// Whether the condition of a static or replacement ability of the permanent in `slot`
/// holds, or it has none: its "as long as" or "while", read for the permanent as "this"
/// and its controller as "you". `ability` names it among the permanent's abilities
/// ([`crate::state::State::abilities`]): one of the face that is up, or one of a card under a
/// merged permanent, which is read as that card's ability, as its triggered abilities are
/// (see [CR 702.140e]): "A mutated permanent has all abilities of each card and token that
/// represents it."
///
/// # Panics
///
/// For an ability lent to the permanent or given to a card that is no permanent, which is never a
/// replacement effect or a rule change with a condition.
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
#[inline]
pub(crate) fn static_condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    static_condition_holds_against(s, t, slot, ability, a, None)
}

/// [`static_condition_holds`] with `attacked`, if given, as "defending player" in place of the
/// player the permanent attacks now: a creature that "can't attack if defending player controls
/// an untapped land" is asked about each player it could attack (see CR 508.1c).
#[inline]
pub(crate) fn static_condition_holds_against<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    attacked: Option<Seat>,
) -> bool {
    let Some(condition) = a.condition() else {
        return true;
    };
    if let Some(holds) = without_a_scene(s, slot, condition) {
        return holds;
    }
    let (card, face, index) = match ability {
        ObjectAbility::Own(index) => {
            let (card, face) = s.definition(slot).record(t);
            (card, face, index)
        }
        ObjectAbility::Merged(..) => {
            let Some((card, face, index, _)) = s.merged_ability(t, slot, ability) else {
                return false;
            };
            (card, face, index)
        }
        ObjectAbility::Granted(k) => return granted_condition_holds(s, t, slot, k, a, attacked),
        ObjectAbility::Lent(..) | ObjectAbility::CardGrant(_) => {
            unreachable!("the card table refuses a condition on a lent rule change")
        }
    };
    let mut subject = ability_of(s, slot, card, face, TriggeredAbility::own(index));
    if let Some(player) = attacked {
        attacking(&mut subject, player);
    }
    condition_holds(s, t, &subject, a)
}

/// Records `player` as the one `subject`'s creature attacks, as an attack trigger does, with the
/// creature as its object.
fn attacking<L: Layout>(subject: &mut PendingTrigger<L>, player: Seat) {
    subject.info = TriggerInfo::new(
        subject.of.source,
        player,
        <L::Count as vellum_kernel::Number>::ZERO,
    );
}

/// [`static_condition_holds_against`] for the `k`th ability granted to the permanent in `slot`, as
/// a Dog given unleash "can't block as long as it has a +1/+1 counter on it" (see CR 702.98a). The
/// permanent with the ability is its "this" and that permanent's controller its "you"
/// (see [CR 113.10]): "An effect that adds an ability will state that the object “gains” or “has”
/// that ability, or similar." Its words are those of the object that grants it.
///
/// [CR 113.10]: https://yawgatog.com/resources/magic-rules/#R11310
#[cold]
#[inline(never)]
fn granted_condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    k: u8,
    a: &Ability,
    attacked: Option<Seat>,
) -> bool {
    let Some(grant) = s.granted_ability(slot, k) else {
        return false;
    };
    let (face, index) = grant.printed(t);
    let ability = TriggeredAbility::of(FaceAbility::Grant(index));
    let mut subject = ability_of(s, slot, grant.card, face, ability);
    if let Some(player) = attacked {
        attacking(&mut subject, player);
    }
    let words = s.ability_words(t, slot, ObjectAbility::Granted(k));
    condition_holds_through(s, t, &subject, a, Some(words))
}

/// The ability `ability` of the object in `slot`, printed on `card`'s `face`, as the trigger
/// it would be with nothing triggering it: the object as "this" and its controller as "you".
#[inline]
pub(crate) fn ability_of<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    card: L::Card,
    face: FaceIx,
    ability: TriggeredAbility,
) -> PendingTrigger<L> {
    ability_controlled_by(s, slot, card, face, ability, s.controller(slot))
}

/// [`ability_of`] for the ability that `ability` names among those of the permanent in `slot`
/// ([`crate::state::State::abilities`]): one of its own, one of a card under a merged permanent, or one
/// granted to it, which is an ability of the object that grants it.
pub(crate) fn subject_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> PendingTrigger<L> {
    let (card, face, ability) = match ability {
        ObjectAbility::Merged(..) if let Some(merged) = s.merged_ability(t, slot, ability) => {
            (merged.0, merged.1, TriggeredAbility::own(merged.2))
        }
        ObjectAbility::Granted(k) if let Some(grant) = s.granted_ability(slot, k) => {
            let (face, index) = grant.printed(t);
            (
                grant.card,
                face,
                TriggeredAbility::of(FaceAbility::Grant(index)),
            )
        }
        ObjectAbility::Own(index) => {
            let (card, face) = s.definition(slot).record(t);
            (card, face, TriggeredAbility::own(index))
        }
        // One that has gone, or that another object lends.
        ObjectAbility::Granted(_)
        | ObjectAbility::Merged(..)
        | ObjectAbility::Lent(..)
        | ObjectAbility::CardGrant(_) => {
            let (card, face) = s.definition(slot).record(t);
            (card, face, TriggeredAbility::default())
        }
    };
    ability_of(s, slot, card, face, ability)
}

/// [`ability_of`] with `controller` as "you" in place of the object's controller, which a card
/// with no owner, in a shared library or graveyard, does not have.
#[inline]
fn ability_controlled_by<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    card: L::Card,
    face: FaceIx,
    ability: TriggeredAbility,
    controller: Seat,
) -> PendingTrigger<L> {
    PendingTrigger {
        of: AbilityRef {
            source: Some(s.object_ref(slot)),
            card,
            face,
            ability,
            controller: controller.into(),
        },
        info: TriggerInfo::default(),
        words: None,
        batch: Default::default(),
    }
}

/// What `read` finds of a scene of `subject` with no resolution: no resolving spell's costs or
/// targets, nothing done yet, and its source's words as they are now. A cast trigger carries
/// its source's paid costs in `subject`, and an enters trigger the X its stack entry will have
/// ([`crate::stack::trigger::trigger_x`]).
#[inline]
pub(crate) fn without_resolution<L: Layout, R>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    direct_words: Option<Words>,
    read: impl FnOnce(&Scene<'_, L>) -> R,
) -> R {
    with_registers(s, t, subject, &Registers::default(), direct_words, read)
}

/// [`without_resolution`] with `registers`, what has been done or chosen so far.
#[inline]
pub(super) fn with_registers<L: Layout, R>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    registers: &Registers<L>,
    direct_words: Option<Words>,
    read: impl FnOnce(&Scene<'_, L>) -> R,
) -> R {
    read(&Scene {
        s,
        t,
        subject,
        costs: None,
        x: crate::stack::trigger::trigger_x(t, subject),
        targets: &[],
        registers,
        words: subject.words.unwrap_or(crate::state::READ_NOW),
        direct_words,
    })
}

/// Whether `objects` names nothing, read for the object in `slot` as "this" and its
/// controller as "you": what an ability of it would find to act on, were it activated now
/// ([`Ability::needs`]).
#[inline]
pub(crate) fn names_nothing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    objects: Objects,
    words: Words,
) -> bool {
    // See CR 607.2a: a linked ability finds only the cards exiled with its own source.
    if objects == Objects::ExiledWithThis {
        return s.exiled_with(t, s.object_ref(slot)).is_empty();
    }
    let (card, face) = s.definition(slot).record(t);
    let subject = ability_of(s, slot, card, face, TriggeredAbility::default());
    without_resolution(s, t, &subject, Some(words), |scene| {
        scene.objects(objects).is_empty()
    })
}

/// Reads an amount through the word map of the ability being evaluated.
pub(crate) fn amount_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    amount: vellum_card::Amount,
    words: Option<Words>,
) -> Result<u8, Full> {
    let (card, face) = s.definition(slot).record(t);
    let subject = ability_of(s, slot, card, face, TriggeredAbility::default());
    without_resolution(s, t, &subject, words, |scene| scene.byte_amount(amount))
}

/// Whether `condition` holds for the permanent in `slot` as "this" and its controller as
/// "you", read through `words`: a mana ability's "Activate only if" (see CR 602.5), read
/// before it is activated.
#[cold]
#[inline(never)]
pub(crate) fn holds_for_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    condition: &Condition,
    words: Words,
) -> bool {
    let (card, face) = s.definition(slot).record(t);
    let subject = ability_of(s, slot, card, face, TriggeredAbility::default());
    without_resolution(s, t, &subject, Some(words), |scene| scene.holds(condition))
}

/// [`holds_for_source`] with `player` as "you", for an ability `player` would activate from a
/// card that has no controller: one with no owner in a shared library or graveyard (see
/// CR 602.2a: "Its controller is the player who activated the ability.").
pub(crate) fn holds_for_activator<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    condition: &Condition,
    words: Words,
) -> bool {
    let subject = of_player(s, t, slot, player);
    without_resolution(s, t, &subject, Some(words), |scene| scene.holds(condition))
}

/// What `read` finds of a scene for a cost of the spell whose card is `spell`, with the object in
/// `slot` as "this" and `player` as "you". The card is read as gone from the zone it is cast from
/// (see CR 601.2a), so that a card still in a graveyard counts no more there than it will once
/// it is on the stack and its total cost is determined (see CR 601.2f).
pub(crate) fn for_cast<L: Layout, R>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    spell: Option<L::Slot>,
    read: impl FnOnce(&Scene<'_, L>) -> R,
) -> R {
    let subject = of_player(s, t, slot, player);
    let registers = Registers {
        leaving: spell,
        ..Registers::default()
    };
    with_registers(s, t, &subject, &registers, None, read)
}

/// The value of `amount`, never below zero, read for the object in `slot` as "this" and
/// `player` as "you": a static ability's "for each" as what it changes is found. A spell's own
/// ability is read with its caster as "you", whose spell it is as the cost is determined
/// (see CR 601.2f), even before the card is on the stack.
pub(crate) fn amount_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    amount: Amount,
) -> Result<u32, Full> {
    let subject = of_player(s, t, slot, player);
    without_resolution(s, t, &subject, None, |scene| scene.count_amount(amount))
}

/// The card types that one or more of `objects` have, as [`Scene::types_among`] gives them, read
/// as [`amount_for`] reads an amount.
#[cold]
#[inline(never)]
pub(crate) fn types_among_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    objects: Objects,
) -> vellum_card::Types {
    let subject = of_player(s, t, slot, player);
    without_resolution(s, t, &subject, None, |scene| scene.types_among(objects))
}

/// [`amount_for`] for the object in `slot` as it enters the battlefield, where a filter "of the
/// chosen type" reads `chosen`, the value it has just chosen. The permanent remembers that value
/// only once it has entered, but the choice comes first (see [CR 614.12a]): "If a replacement effect
/// that modifies how a permanent enters the battlefield requires a choice, that choice is made
/// before the permanent enters the battlefield."
///
/// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
#[cold]
#[inline(never)]
pub(crate) fn amount_for_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    amount: Amount,
    chosen: Option<ChosenValue<L>>,
) -> Result<u32, Full> {
    let subject = of_player(s, t, slot, player);
    let registers = Registers {
        chosen,
        ..Registers::default()
    };
    with_registers(s, t, &subject, &registers, None, |scene| {
        scene.count_amount(amount)
    })
}

/// What `objects` names for `player`, as "you", with the object in `slot` as "this", outside
/// any resolution: what a permanent acts on as it enters.
#[cold]
#[inline(never)]
pub(crate) fn objects_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    objects: Objects,
) -> Bitboard<L::Slot> {
    let subject = of_player(s, t, slot, player);
    without_resolution(s, t, &subject, None, |scene| scene.objects(objects))
}

/// [`amount_for`] with `target` as the one target of the ability whose cost it lowers: "for each
/// color of the creature it targets", before the ability is on the stack or as its total cost is
/// found (see CR 601.2f).
#[cold]
#[inline(never)]
pub(crate) fn amount_aimed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    amount: Amount,
    target: L::Slot,
) -> Result<u32, Full> {
    let subject = of_player(s, t, slot, player);
    let targets = [Target::object(
        vellum_card::SpecIx::new(0),
        s.object_ref(target),
    )];
    let mut registers = Registers::default();
    for (place, _) in crate::state::placed(&targets) {
        registers.legal.insert(place);
    }
    Scene {
        s,
        t,
        subject: &subject,
        costs: None,
        x: L::Count::default(),
        targets: &targets,
        registers: &registers,
        words: crate::state::READ_NOW,
        direct_words: None,
    }
    .count_amount(amount)
}

/// The value of `amount`, never below zero, read for the triggered ability `subject` as it is
/// put on the stack: how many modes "choose up to X" allows (see CR 700.2b).
#[cold]
#[inline(never)]
pub(crate) fn amount_of_trigger<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    amount: Amount,
) -> Result<u32, Full> {
    without_resolution(s, t, subject, None, |scene| scene.count_amount(amount))
}

/// Whether the condition of `ability`, a static ability of the object in `slot`, holds with
/// `player` as "you" ([`amount_for`]).
pub(crate) fn condition_holds_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    ability: &Ability,
) -> bool {
    condition_holds(s, t, &of_player(s, t, slot, player), ability)
}

/// Whether `condition` holds with the object in `slot` as "this" and `player` as "you",
/// such as a modal spell's cast-time extra-mode condition (see CR 601.2b).
#[cold]
#[inline(never)]
pub(crate) fn holds_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    condition: &Condition,
) -> bool {
    holds(s, t, &of_player(s, t, slot, player), condition)
}

/// [`holds_for`] with `that` as "that player": "who has at least two fewer creature cards in
/// their graveyard than you do", asked of each player a target could be (see CR 601.2c).
#[cold]
#[inline(never)]
pub(crate) fn holds_about<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
    that: Seat,
    condition: &Condition,
) -> bool {
    let mut subject = of_player(s, t, slot, you);
    subject.info = TriggerInfo::new(None, that, Default::default());
    holds(s, t, &subject, condition)
}

/// The object in `slot` as the source of an ability with nothing triggering it, with `player`
/// as its controller.
pub(super) fn of_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> PendingTrigger<L> {
    let (card, face) = s.definition(slot).record(t);
    ability_controlled_by(s, slot, card, face, TriggeredAbility::default(), player)
}

/// Whether an ability's condition holds, or it has none, read for `subject`: the ability
/// as the trigger it would be, with its source and its controller as "you". A triggered
/// ability's intervening "if" is read this way as it triggers and again as it resolves
/// (see [CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034)): "When the trigger event
/// occurs, the ability checks whether the stated condition is true. The ability triggers only
/// if it is; otherwise it does nothing. If the ability triggers, it checks the stated
/// condition again as it resolves." A static ability's "as long as" or "while" is read this
/// way too, as often as it is asked.
#[inline]
pub(crate) fn condition_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    ability: &Ability,
) -> bool {
    condition_holds_through(s, t, subject, ability, None)
}

/// Reads an intervening condition with a grant's word map before it enters the queue.
#[inline]
pub(crate) fn condition_holds_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    ability: &Ability,
    words: Option<Words>,
) -> bool {
    ability.condition().is_none_or(|condition| {
        // see CR 720.3a: "if [condition] and this Case is not solved".
        let can_solve = ability.designation() != vellum_card::Designation::ToSolve
            || subject
                .of
                .source
                .and_then(|source| s.permanent(source))
                .is_some_and(|case| !s.is_solved(case.slot()));
        can_solve && without_resolution(s, t, subject, words, |scene| scene.holds(condition))
    })
}

/// Whether `condition` holds for a triggered ability, read for its source as "this" and its
/// controller as "you", before it is on the stack: an intervening "if" (see CR 603.4) or a state
/// trigger's condition (see CR 603.8).
pub(crate) fn holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    condition: &Condition,
) -> bool {
    holds_through(s, t, subject, condition, None)
}

/// The players that `players` names for the triggered ability `of`, read before it triggers: with
/// its source as "this" and its controller as "you", and no event or resolution to name one.
pub(crate) fn players_named<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    players: Players,
) -> PlayerSet {
    let subject = PendingTrigger {
        of: *of,
        info: TriggerInfo::default(),
        words: None,
        batch: Default::default(),
    };
    without_resolution(s, t, &subject, None, |scene| scene.players(players))
}

/// The players that `players` names for a static ability of the permanent in `slot`, with it as "this"
/// and its controller as "you".
pub(crate) fn players_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    players: Players,
) -> PlayerSet {
    let subject = of_player(s, t, slot, s.controller(slot));
    without_resolution(s, t, &subject, None, |scene| scene.players(players))
}

/// [`holds`] with the condition read through `words`, those of the text that granted the ability,
/// or through its source's if there are none.
pub(crate) fn holds_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    subject: &PendingTrigger<L>,
    condition: &Condition,
    words: Option<Words>,
) -> bool {
    without_resolution(s, t, subject, words, |scene| scene.holds(condition))
}
