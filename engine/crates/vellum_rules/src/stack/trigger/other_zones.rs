//! Trigger matching off the main path of [`super::match_event`], out of line: the abilities
//! of objects outside the battlefield that work where they are, as events happen and as
//! permanents leave, the triggered abilities that copy exceptions give the permanents that
//! are copies, those that continuous effects grant permanents, and those of the cards under a
//! merged permanent.
//!
//! Implements: none. Matches triggers under the rules declared by its parent module.

use super::{
    Departure, ability, away, away_controllers, exile_grants, keep_last_known, look_back,
    look_back_kinds, of_permanent,
};
use crate::card::{FaceAbility, FaceIx, Trigger, Words};
use crate::fixed::Full;
use crate::game::{designations, radiation};
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::query::Copiable;
use crate::replacement::event::{EventKind, Listens, MatchedEvent, Reason, Recipient};
use crate::state::{
    AbilityController, AbilityMask, AbilityRef, CounterKind, GrantRow, GrantSource, ObjectRef,
    State, TriggeredAbility, Zone,
};
use crate::table::{Capability, GameTable};
use vellum_card::{Modification, PlayerDesignation, Players};
use vellum_kernel::listener;
use vellum_kernel::memos::ObjectMarks;

/// What [`super::visit_kind`] does with each ability that listens. A `dyn` function, so that the
/// visitors here are compiled once for each layout and not once for each event matched.
pub(super) type Visit<'a, L> = &'a mut dyn FnMut(
    &mut State<L>,
    &Trigger,
    AbilityRef<L, TriggeredAbility>,
    Option<Words>,
) -> Result<(), Full>;

/// Visits the listeners of kind `k` among the triggered abilities that copy exceptions give
/// the permanents that are copies ([`Copiable::given_abilities`]), in the order of the
/// battlefield (see [CR 707.9a]): "This ability becomes part of the copiable values for the copy,
/// along with any other abilities that were copied." No face of a copy's definition lists such
/// an ability, so the table's listeners do not hold it. Out of line: only a game with a card
/// whose exception gives one looks ([`Capability::GivesTriggers`]).
///
/// It matches the triggered abilities of the faces of the cards under a merged permanent too
/// ([`Copiable::merged_faces`]), from the table's listeners of those faces (see [CR 702.140e]): "A
/// mutated permanent has all abilities of each card and token that represents it." Only a game
/// with mutate has them ([`Capability::Merges`]).
///
/// A permanent that lost all its abilities, or all but mana abilities, has none of these
/// ([`State::lost_beyond_mana`]): a triggered mana ability adds its mana as another changes what
/// a tap makes, and is not matched here.
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each card under a merged permanent by the face it has there"
)]
pub(super) fn match_given<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if !s.has_text_beyond_face(slot) || s.lost_beyond_mana(slot) {
            continue;
        }
        let values = s.text_values(slot);
        for (card, face, grant) in values.given_abilities(t) {
            let given = TriggeredAbility::of(FaceAbility::Grant(grant));
            let of = of_permanent(s, slot, card, face, given);
            let a = ability(t, &of);
            let Some(trigger) = a.trigger() else {
                continue;
            };
            let listens = listener::listens_to(trigger, a.zones());
            if matches!(listens, Ok(Some(kind)) if kind == k) {
                visit(s, trigger, of, None)?;
            }
        }
        for (card, face) in values.merged_faces(t) {
            let of = of_permanent(s, slot, card, face, TriggeredAbility::default());
            for l in t.listeners(card, face, k) {
                let ability_def = &t.def(card).face(face).abilities[l.ability.index()];
                if crate::objects::designation::available(s, t, slot, ability_def) {
                    let ability = TriggeredAbility::own(l.ability);
                    visit(s, l.trigger, AbilityRef { ability, ..of }, None)?;
                }
            }
        }
    }
    Ok(())
}

/// Whether [`match_granted`] may find a listener of the kinds in `mask`: some permanent is granted
/// an ability.
#[inline]
pub(super) fn may_match_granted<L: Layout>(s: &State<L>, t: &GameTable, mask: Listens) -> bool {
    t.listens_granted().intersects(mask) && !s.grant_rows().is_empty()
}

/// Visits the listeners of kind `k` among the triggered abilities that continuous effects
/// grant the permanents on the battlefield, in the order of the battlefield and, for each
/// permanent, of the rows of the table of grants it has ([`State::grant_rows`]). A permanent
/// "has" each such ability (see [CR 613.1f]): "Layer 6: Ability-adding effects, keyword
/// counters, ability-removing effects, and effects that say an object can't have an ability
/// are applied." So the permanent is the ability's source and its controller controls it. Two
/// rows of one grant, as two Harmonic Slivers make, are two instances of the ability (see
/// [CR 113.2c]): "If an object has multiple instances of the same ability, each instance
/// functions independently." Each triggers on its own. An effect that removes abilities after
/// a grant clears the permanent's bit for that row, so the permanent has no trigger to match.
///
/// Out of line: only a game with a card that grants a triggered ability looks
/// ([`Capability::GrantsTriggers`]).
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
#[cold]
#[inline(never)]
pub(super) fn match_granted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    e: Option<&MatchedEvent<L>>,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    let mut listening = 0;
    for (i, row) in s.grant_rows().iter().enumerate() {
        if !row.is_lent()
            && t.granted_trigger(row.card, row.grant)
                .is_some_and(|l| l.kind == k)
        {
            listening |= 1 << i;
        }
    }
    if listening == 0 {
        return match_lent(s, t, k, visit);
    }
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        let mut rows = L::AbilityMask::from_bits(s.layer_results()[i].granted.bits() & listening);
        while !rows.is_empty() {
            let row = s.grant_rows()[rows.lowest()];
            rows = rows.without_lowest();
            let l = t
                .granted_trigger(row.card, row.grant)
                .expect("a listening grant");
            let (face, index) = row.grant_ref().printed(t);
            let ability = TriggeredAbility::of(FaceAbility::Grant(index));
            let of = of_permanent(s, slot, row.card, face, ability);
            if super::limits::used_up(s, t, &of, row) {
                continue;
            }
            // "Equipped creature has '... you may sacrifice Sunfire Torch'": the granting
            // permanent goes with the trigger (see CR 201.5a).
            let granter = if let GrantSource::Permanent(granter) = row.source
                && t.can(Capability::ReadsGranter)
                && super::ability(t, &of).names_granter()
            {
                Some(s.object_ref(granter))
            } else {
                None
            };
            // "Deals damage to the player who cast [this spell]": the row says who that is, so once
            // the damage is known to be theirs the trigger asks for no player.
            let theirs;
            let trigger = if l.trigger.is_about_the_caster() {
                if !e.is_some_and(|e| deals_damage_to_the_caster(s, row, e)) {
                    continue;
                }
                theirs = l.trigger.whose(Players::EachPlayer);
                &theirs
            } else {
                l.trigger
            };
            for _ in 0..instances(s, t, slot, row) {
                let words = Some(s.grant_words(row));
                match (granter, e) {
                    (Some(_), Some(e)) => {
                        super::fire_granted(s, t, trigger, of, e, words, granter)?;
                    }
                    _ => visit(s, trigger, of, words)?,
                }
            }
        }
    }
    match_lent(s, t, k, visit)
}

/// Whether `e` is damage dealt to the player that the ability `row` grants is about, the one who
/// cast the spell that granted it ([`State::grant_player`]). A copy that was not cast has none.
#[cold]
#[inline(never)]
fn deals_damage_to_the_caster<L: Layout>(
    s: &State<L>,
    row: GrantRow<L>,
    e: &MatchedEvent<L>,
) -> bool {
    matches!(*e, MatchedEvent::Damage { to: Recipient::Player(player), .. }
        if s.grant_player(row) == Some(player))
}

/// How many instances of the ability `row` grants the permanent in `slot` has: one, or, of the
/// row that exalted counters share, one for each of its exalted counters. Each counter "causes
/// that object to gain that keyword" (see CR 122.1b), and "each instance functions
/// independently" (see CR 113.2c), so exalted triggers once for each.
fn instances<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, row: GrantRow<L>) -> u64 {
    use vellum_kernel::UnsignedNumber as _;
    let exalted = row.source == GrantSource::Counter
        && t.counter_grant(CounterKind::Exalted) == Some(row.grant_ref());
    if exalted {
        s.counters_of(slot, CounterKind::Exalted).to_u64()
    } else {
        1
    }
}

/// A triggered ability a permanent is lent, and its trigger ([`lent`]).
type LentTrigger<L> = (AbilityRef<L, TriggeredAbility>, Trigger);

/// The triggered abilities of kind `k` that lending effects give the permanents on the
/// battlefield ([`State::lends_triggers`]), as abilities of those permanents: Koh, the Face
/// Stealer "has all activated and triggered abilities of the last chosen card". They come in the
/// order [`State::abilities`] lists them for each permanent, after those that
/// [`match_granted`] visits. The ability is named by its card, face and place, as one of a card
/// under a merged permanent is, and its source is the permanent (see [CR 201.5]): "Text that
/// refers to the object it’s on by name means just that particular object".
///
/// Out of line: only a game with a card that lends triggered abilities looks
/// ([`Capability::LendsTriggers`]).
///
/// [CR 201.5]: https://yawgatog.com/resources/magic-rules/#R2015
#[cold]
#[inline(never)]
pub(super) fn lent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    k: EventKind,
) -> Result<Vec<LentTrigger<L>>, Full> {
    let mut found = Vec::new();
    let rows: Vec<_> = (s.grant_rows().iter().enumerate())
        .map(|(i, &row)| (i, s.lends_triggers(t, row)))
        .filter(|(_, donors)| !donors.is_empty())
        .collect();
    if rows.is_empty() {
        return Ok(found);
    }
    for (i, &slot) in s.battlefield().iter().enumerate() {
        let granted = s.layer_results()[i].granted;
        for &(row, donors) in rows.iter().filter(|&&(row, _)| granted.has_row(row)) {
            debug_assert!(row < L::AbilityMask::WIDTH);
            for &donor in s.in_game_order(t, donors)?.iter() {
                let (card, face) = s.definition(donor).record(t);
                for l in t.listeners(card, face, k) {
                    let ability = TriggeredAbility::own(l.ability);
                    found.push((of_permanent(s, slot, card, face, ability), *l.trigger));
                }
            }
        }
    }
    Ok(found)
}

/// Visits the triggered abilities of kind `k` that lending effects give ([`lent`]).
fn match_lent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    if t.can(Capability::LendsTriggers) {
        for (of, trigger) in lent(s, t, k)? {
            visit(s, &trigger, of, Some(Words::NONE))?;
        }
    }
    Ok(())
}

/// [`super::match_look_back`] for the triggered abilities that continuous effects grant the
/// permanents on the battlefield ([`match_granted`]), against each permanent of the event that
/// is about to leave. The event has not happened yet, so the table of grants and each
/// permanent's rows of it are still those of the battlefield just before the event, which is
/// what a trigger that looks back reads (see [CR 603.10a]). For those (see [CR 603.10]), "the
/// game “looks back in time” to determine if those abilities trigger, using the existence of
/// those abilities and the appearance of objects immediately prior to the event." A creature
/// that has "When this creature dies, ..." until end of turn triggers as it dies, and the
/// trigger resolves from the granting card's grants, so nothing needs the grant once it has
/// left. Out of line: only a game with a card that grants a trigger that looks back looks.
///
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
/// [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
#[cold]
#[inline(never)]
pub(super) fn look_back_granted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone, Reason)>,
) -> Result<(), Full> {
    for (left, to, reason) in leaving {
        let mut listening = 0;
        for (i, row) in s.grant_rows().iter().enumerate() {
            if !row.is_lent()
                && t.granted_trigger(row.card, row.grant).is_some_and(|l| {
                    !l.trigger.batched && look_back_kinds(to, reason).any(|kind| kind == l.kind)
                })
            {
                listening |= 1 << i;
            }
        }
        let mut lending = Vec::new();
        if t.can(Capability::LendsTriggers) {
            for kind in look_back_kinds(to, reason) {
                lending.extend(lent(s, t, kind)?);
            }
        }
        if listening == 0 && lending.is_empty() {
            continue;
        }
        let object = s.object_ref(left);
        let waiting = s.triggers().len();
        for i in 0..s.battlefield().len() {
            let slot = s.battlefield()[i];
            let mut rows =
                L::AbilityMask::from_bits(s.layer_results()[i].granted.bits() & listening);
            while !rows.is_empty() {
                let row = s.grant_rows()[rows.lowest()];
                rows = rows.without_lowest();
                let l = t
                    .granted_trigger(row.card, row.grant)
                    .expect("a listening grant");
                let (face, index) = row.grant_ref().printed(t);
                let ability = TriggeredAbility::of(FaceAbility::Grant(index));
                let of = of_permanent(s, slot, row.card, face, ability);
                if super::limits::used_up(s, t, &of, row) {
                    continue;
                }
                let words = s.grant_words(row);
                look_back(
                    s,
                    t,
                    l.trigger,
                    of,
                    &words,
                    Departure { object, to, reason },
                    true,
                )?;
            }
        }
        for (of, trigger) in lending.iter().filter(|(_, trigger)| !trigger.batched) {
            look_back(
                s,
                t,
                trigger,
                *of,
                &Words::NONE,
                Departure { object, to, reason },
                true,
            )?;
        }
        keep_last_known(s, t, object, waiting)?;
    }
    Ok(())
}

/// [`super::match_look_back`] for the triggered abilities that copy exceptions give the permanents
/// that are copies ([`match_given`]): a token with "When this token leaves the battlefield" sees
/// itself leave. Out of line: only a game with a card whose exception gives one looks
/// ([`Capability::GivesTriggers`]).
#[cold]
#[inline(never)]
pub(super) fn look_back_given<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone, Reason)>,
) -> Result<(), Full> {
    for (left, to, reason) in leaving {
        let object = s.object_ref(left);
        let waiting = s.triggers().len();
        for i in 0..s.battlefield().len() {
            let slot = s.battlefield()[i];
            if !s.has_text_beyond_face(slot) || s.lost_beyond_mana(slot) {
                continue;
            }
            for (card, face, grant) in s.text_values(slot).given_abilities(t) {
                let given = TriggeredAbility::of(FaceAbility::Grant(grant));
                let of = of_permanent(s, slot, card, face, given);
                let a = ability(t, &of);
                let Some(trigger) = a.trigger().filter(|trigger| !trigger.batched) else {
                    continue;
                };
                let listens = listener::listens_to(trigger, a.zones());
                if matches!(listens, Ok(Some(k)) if look_back_kinds(to, reason).any(|kind| kind == k))
                {
                    let words = s.words_of(slot);
                    look_back(
                        s,
                        t,
                        trigger,
                        of,
                        &words,
                        Departure { object, to, reason },
                        false,
                    )?;
                }
            }
        }
        keep_last_known(s, t, object, waiting)?;
    }
    Ok(())
}

/// [`super::match_look_back`] for the triggered abilities of the cards under a merged
/// permanent ([`Copiable::merged_faces`]), as the permanent `left` leaves for `to`: a card
/// under it that says "when this creature dies" sees the permanent die, once, however many
/// cards it is made of (see [CR 731.3]): "If a merged permanent leaves the battlefield, one
/// permanent leaves the battlefield". As the permanent is now, just before it leaves (CR 603.10a).
/// Out of line: only a game with mutate looks ([`Capability::Merges`]).
///
/// [CR 731.3]: https://yawgatog.com/resources/magic-rules/#R7313
#[cold]
#[inline(never)]
pub(super) fn look_back_merged<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    left: L::Slot,
    to: Zone,
    reason: Reason,
) -> Result<(), Full> {
    let object = s.object_ref(left);
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if !s.has_text_beyond_face(slot) || s.lost_beyond_mana(slot) {
            continue;
        }
        let values = s.text_values(slot);
        let words = s.words_of(slot);
        for (card, face) in values.merged_faces(t) {
            let of = of_permanent(s, slot, card, face, TriggeredAbility::default());
            for kind in look_back_kinds(to, reason) {
                for l in t.listeners(card, face, kind).filter(|l| !l.trigger.batched) {
                    let ability = TriggeredAbility::own(l.ability);
                    look_back(
                        s,
                        t,
                        l.trigger,
                        AbilityRef { ability, ..of },
                        &words,
                        Departure { object, to, reason },
                        false,
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// Visits the listeners of kind `k` among the abilities of the objects outside the battlefield
/// that work where they are ([`away`]), once for each of the players who control them
/// ([`away_controllers`]). Out of line: most games have none.
#[cold]
#[inline(never)]
pub(super) fn match_away<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    for &slot in s.in_game_order(t, away(s, t))?.iter() {
        let zone = s.object(slot).zone();
        let (card, face) = s.definition(slot).record(t);
        let source = Some(s.object_ref(slot));
        for controller in away_controllers(s, slot).in_seat_order() {
            let controller = controller.into();
            for l in t.away_listeners(card, face, k) {
                if l.zones.contains(zone)
                    && s.has_ability(slot, l.ability)
                    && !s.lost_abilities_in_graveyard(t, slot)
                {
                    let ability = TriggeredAbility::own(l.ability);
                    let of = AbilityRef {
                        source,
                        card,
                        face,
                        ability,
                        controller,
                    };
                    visit(s, l.trigger, of, None)?;
                }
            }
            if zone == Zone::Stack && t.can(Capability::GivesItsSpellTriggers) {
                visit_given_to_spell(s, t, k, slot, controller, visit)?;
            }
            if t.can(Capability::GivesSuspend) && s.marks(slot).contains(ObjectMarks::SUSPEND) {
                visit_given_suspend(s, t, k, source, controller, visit)?;
            }
            if t.can(Capability::GivesExiledTriggers) || t.can(Capability::GivesItsSpellTriggers) {
                exile_grants::visit(s, t, k, slot, controller, visit)?;
            }
        }
    }
    Ok(())
}

/// Visits the triggered abilities of kind `k` that the spell in `slot` gives itself with a static
/// ability that works on the stack ([`vellum_kernel::elsewhere::on_the_stack`]), as "This spell has
/// cascade as long as there are four or more card types among cards in your graveyard" does. The
/// "as long as" is read as the event happens, and not again as the triggered ability resolves:
/// whether the spell has the ability matters only as it triggers (see CR 603.10, whose exceptions
/// this is none of).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a spell has the abilities of the face it is cast as, by their place on it"
)]
pub(super) fn visit_given_to_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    slot: L::Slot,
    controller: AbilityController<L>,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    let what = s.definition(slot);
    let (card, face) = what.record(t);
    let printed = what.face(t);
    let Some(you) = s.controller_or_owner(slot) else {
        return Ok(());
    };
    for giver in printed.abilities {
        let Some(spec) = vellum_kernel::elsewhere::on_the_stack(giver) else {
            continue;
        };
        for modification in spec.modifications {
            let Modification::Grant(grant) = *modification else {
                unreachable!("the vocabulary check admits only abilities given to the spell");
            };
            let given = &printed.grants[grant.index()];
            if vellum_kernel::elsewhere::kind_of(given) != Some(k)
                || (spec.condition.as_ref())
                    .is_some_and(|c| !crate::interpret::holds_for(s, t, slot, you, c))
            {
                continue;
            }
            crate::coverage::hit(giver);
            let of = AbilityRef {
                source: Some(s.object_ref(slot)),
                card,
                face,
                ability: TriggeredAbility::of(FaceAbility::Grant(grant)),
                controller,
            };
            let trigger = given.trigger().expect("a triggered ability");
            visit(s, trigger, of, None)?;
        }
    }
    Ok(())
}

/// Visits the listeners of kind `k` among suspend's two triggered abilities for `source`, a card
/// in exile that an effect gave suspend (see [CR 702.62a]): they are the card's, as those it
/// prints would be, and are kept in the table's definition of them
/// ([`GameTable::suspend_card`]).
///
/// [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
fn visit_given_suspend<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    source: Option<ObjectRef<L>>,
    controller: AbilityController<L>,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    let card = t
        .suspend_card()
        .expect("a game that gives a card suspend has its abilities");
    for l in t.away_listeners(card, FaceIx::FRONT, k) {
        let of = AbilityRef {
            source,
            card,
            face: FaceIx::FRONT,
            ability: TriggeredAbility::own(l.ability),
            controller,
        };
        visit(s, l.trigger, of, None)?;
    }
    Ok(())
}

/// [`super::match_look_back`] for the abilities of objects outside the battlefield that work where they
/// are ([`away`]): a card in a graveyard that says "whenever a creature dies" sees each creature of
/// the batch die. Out of line: most games have none.
#[cold]
#[inline(never)]
pub(super) fn look_back_away<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone, Reason)>,
) -> Result<(), Full> {
    let away = s.in_game_order(t, away(s, t))?;
    for (left, to, reason) in leaving {
        let object = s.object_ref(left);
        let waiting = s.triggers().len();
        for &slot in away.iter() {
            let zone = s.object(slot).zone();
            let words = s.words_of(slot);
            let (card, face) = s.definition(slot).record(t);
            let source = Some(s.object_ref(slot));
            for controller in away_controllers(s, slot).in_seat_order() {
                let controller = controller.into();
                for kind in look_back_kinds(to, reason) {
                    for l in t.away_listeners(card, face, kind) {
                        if !l.trigger.batched
                            && l.zones.contains(zone)
                            && s.has_ability(slot, l.ability)
                            && !s.lost_abilities_in_graveyard(t, slot)
                        {
                            let ability = TriggeredAbility::own(l.ability);
                            let of = AbilityRef {
                                source,
                                card,
                                face,
                                ability,
                                controller,
                            };
                            look_back(
                                s,
                                t,
                                l.trigger,
                                of,
                                &words,
                                Departure { object, to, reason },
                                false,
                            )?;
                        }
                    }
                }
            }
        }
        keep_last_known(s, t, object, waiting)?;
    }
    Ok(())
}

/// [`super::match_look_back`] for the abilities of each player's emblems (see [CR 114.4]):
/// "Abilities of emblems function in the command zone." An emblem that says "whenever a creature
/// dies" sees each creature of the batch die. Its source is the emblem's object in the command
/// zone, and no words of its own are changed. Out of line: only a game with such an emblem comes here
/// ([`crate::table::Capability::EmblemsLookBack`]).
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
#[cold]
#[inline(never)]
pub(super) fn look_back_emblems<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    leaving: impl Iterator<Item = (L::Slot, Zone, Reason)>,
) -> Result<(), Full> {
    for (left, to, reason) in leaving {
        let object = s.object_ref(left);
        let waiting = s.triggers().len();
        for controller in s.players().in_seat_order() {
            for index in 0..s.player(controller).emblems().len() {
                let card = s.player(controller).emblems()[index];
                let mut source = None;
                for kind in look_back_kinds(to, reason) {
                    for l in t.listeners(card, FaceIx::FRONT, kind) {
                        if l.trigger.batched {
                            continue;
                        }
                        source = source.or_else(|| s.emblem_object(controller, index));
                        let of = AbilityRef {
                            source,
                            card,
                            face: FaceIx::FRONT,
                            ability: TriggeredAbility::own(l.ability),
                            controller: controller.into(),
                        };
                        let departure = Departure { object, to, reason };
                        look_back(s, t, l.trigger, of, &Words::NONE, departure, false)?;
                    }
                }
            }
        }
        keep_last_known(s, t, object, waiting)?;
    }
    Ok(())
}

/// Out of line: matches triggered abilities of player designations (monarch, initiative) in
/// games that have them, and that of rad counters, which the active player controls
/// ([`crate::game::radiation`]).
#[cold]
#[inline(never)]
pub(super) fn visit_designations<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    for designation in PlayerDesignation::ALL {
        if let Some((holder, card)) = designations::held(s, t, designation) {
            visit_of(s, t, k, holder, card, None, visit)?;
        }
    }
    if let Some((active, card)) = radiation::watching(s, t, k) {
        visit_of(s, t, k, active, card, None, visit)?;
    }
    Ok(())
}

/// Visits the listeners of kind `k` on `controller`'s emblem `index`. Its source is the
/// emblem's object in the command zone (see
/// [CR 113.7](https://yawgatog.com/resources/magic-rules/#R1137)): "The source of an ability is
/// the object that generated it."
pub(super) fn visit_emblem<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    controller: Seat,
    index: usize,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    let card = s.player(controller).emblems()[index];
    if !Copiable::<L>::of_card(card).may_listen(t).hears(k) {
        return Ok(());
    }
    let source = s.emblem_object(controller, index);
    visit_of(s, t, k, controller, card, source, visit)
}

/// Visits the listeners of kind `k` on `card`, an emblem or a designation, whose source is
/// `source`.
fn visit_of<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    k: EventKind,
    controller: Seat,
    card: L::Card,
    source: Option<ObjectRef<L>>,
    visit: Visit<'_, L>,
) -> Result<(), Full> {
    if !Copiable::<L>::of_card(card).may_listen(t).hears(k) {
        return Ok(());
    }
    for l in t.listeners(card, FaceIx::FRONT, k) {
        let of = AbilityRef {
            source,
            card,
            face: FaceIx::FRONT,
            ability: TriggeredAbility::own(l.ability),
            controller: controller.into(),
        };
        visit(s, l.trigger, of, None)?;
    }
    Ok(())
}
