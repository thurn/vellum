//! What a resolved spell does last: an instant or sorcery leaves the stack, and a permanent spell
//! enters the battlefield with what it was cast with.
//!
//! Implements: none. The rules cited are its parent module's and others'.

use vellum_card::definition::Shape;
use vellum_kernel::Number as _;
use vellum_kernel::memos::Memo;

use super::cast_for;
use super::cast_memories;
use crate::bitboard::Bitboard;
use crate::card::{CastingKind, CastingOption, Face, FaceIx};
use crate::casting;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Entry, Reason, Sink};
use crate::state::{MoveReplacement, StackEntry, State, Zone};
use crate::table::{Capability, GameTable};

/// CR 608.2n: "As the final part of an instant or sorcery spell's resolution, the spell
/// is put into its owner's graveyard." A spell that moved itself, as Time Spiral does, has
/// already left the stack.
#[inline]
pub(in crate::stack) fn finish_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    shape: Shape,
) -> Result<(), Full> {
    if let Some(spell) = entry.spell().and_then(|spell| s.spell(spell)) {
        if entry.face() == FaceIx::BACK && matches!(shape, Shape::Adventure | Shape::Omen) {
            return casting::finish_inset(s, t, sink, entry, spell, shape);
        }
        let slot = spell.slot();
        casting::finish_resolving(s, t, sink, entry)?;
        if t.can(Capability::Haunts) {
            queue_spell_haunt(s, t, slot, entry)?;
        }
    }
    Ok(())
}

/// Queues the haunt triggered ability of an instant or sorcery spell that just landed in a
/// graveyard during its resolution (see CR 702.55a). Does nothing for a spell copy, a spell
/// sent elsewhere (such as exiled by flashback or rebound), or a face without `Ability::haunt_spell`.
/// The trigger belongs to the card's owner because a card in a graveyard has no controller
/// (see CR 113.8).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a graveyard has the printed abilities of the face that resolved"
)]
fn queue_spell_haunt<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: &StackEntry<L>,
) -> Result<(), Full> {
    if s.object(slot).zone() != Zone::Graveyard || s.object(slot).is_token() {
        return Ok(());
    }
    let Some(owner) = s.object(slot).owner() else {
        return Ok(());
    };
    let (card, face) = (entry.card(), entry.face());
    let abilities = t.def(card).face(face).abilities;
    for (index, ability) in abilities.iter().enumerate() {
        if ability.is_haunt_spell()
            && let Ok(index) = u8::try_from(index)
        {
            s.queue_trigger(crate::state::PendingTrigger {
                of: crate::state::AbilityRef {
                    source: Some(s.object_ref(slot)),
                    card,
                    face,
                    ability: crate::state::TriggeredAbility::own(crate::card::AbilityIx::new(
                        index,
                    )),
                    controller: owner.into(),
                },
                info: crate::state::TriggerInfo::default(),
                words: None,
                batch: Default::default(),
            })?;
        }
    }
    Ok(())
}

/// Whether `entry`, a spell of the face `face`, is a mutating creature spell: one cast for
/// its mutate cost (see [CR 702.140a]): "If you do, it becomes a mutating creature spell". Its
/// spell ability merges it with its target as it resolves ([`vellum_card::Effect::Mutate`]).
///
/// [CR 702.140a]: https://yawgatog.com/resources/magic-rules/#R702140a
pub(in crate::stack) fn mutating<L: Layout>(face: &Face, entry: &StackEntry<L>) -> bool {
    !entry.costs().is_empty()
        && (entry.costs().listed(face)).any(|o| matches!(o, CastingOption::Mutate { .. }))
}

/// A permanent spell resolves, entering with what it was cast with: kicked, its offspring
/// cost or impending cost paid, and X.
///
/// [CR 608.3a](https://yawgatog.com/resources/magic-rules/#R6083a): "If the object that's
/// resolving has no targets, it becomes a permanent and enters the battlefield under the
/// control of the spell's controller." [CR 608.3c](https://yawgatog.com/resources/magic-rules/#R6083c):
/// "If the object that's resolving is an Aura spell, it becomes a permanent and is put onto the
/// battlefield under the control of the spell's controller attached to the player or object it
/// was targeting." see [CR 712.10](https://yawgatog.com/resources/magic-rules/#R71210): "a
/// resolving double-faced spell that becomes a permanent is put onto the battlefield with the
/// same face up that was face up on the stack."
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the resolving spell"
)]
pub(in crate::stack) fn enter_battlefield<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
) -> Result<(), Full> {
    let spell = entry.spell().expect("a spell's card");
    let face = t.def(entry.card()).face(entry.face());
    let mut how = Entry {
        controller: Some(entry.controller()),
        face: entry.face(),
        x: entry.x,
        // An Aura spell's target; a mutating creature spell entering as a creature attaches
        // to nothing.
        attach: if mutating(face, entry) {
            None
        } else {
            entry.targets.as_slice().first().and_then(|target| {
                use vellum_kernel::Attachment;
                target
                    .as_object()
                    .map(|r| Attachment::Object(r.slot))
                    .or_else(|| target.as_player().map(Attachment::Player))
            })
        },
        ..Entry::default()
    };
    if !entry.costs().is_empty() {
        how.paid = entry.costs().kinds(face, t.keyed_grants());
        let copied = s.object(spell.slot).is_token();
        cast_for::counters(entry, face, t.keyed_grants(), copied, &mut how)?;
    }
    if entry.paid().is_some() {
        how.returned = crate::interpret::returned_mana_value(s, t, entry)?;
    }
    if t.can(Capability::ManaSpent) {
        crate::casting::carry_mana_spent(s, t, spell.slot, entry.card(), entry.face(), &mut how);
    }
    if t.can(Capability::MarksMana) {
        how.spent_from = casting::mana_sources(s, t, spell.slot, entry.card(), entry.face());
    }
    how.kicked = casting::times_kicked(s, t, spell.slot);
    if t.can(Capability::ReadsConvokers) {
        how.convoked = s.convoked_by(spell.slot);
    }
    if t.can(Capability::ReadsEmergeToughness) {
        how.emerge_toughness = s.emerge_toughness(spell.slot);
    }
    if t.can(Capability::PaysWithObjects) {
        how.delved = s.delved_keywords(spell.slot);
    }
    if t.can(Capability::ReadsChosen) {
        how.chosen_type = s.chosen_of(spell.slot, vellum_card::ChosenKind::CreatureType);
    }
    let gift = casting::gift::promised(s, t, spell.slot);
    // Read while it is still the spell, for the permanent to remember.
    let first_cast = (t.tallies().ranks_casts())
        .then(|| s.first_cast_kinds(spell.slot))
        .flatten();
    // A copy of a spell, which is a token, was not cast (see CR 707.10: "a copy of a spell isn't
    // cast"), though a cast copy of a card remembers that it was (see CR 707.12).
    let noted = t.can(Capability::NotesCasters)
        && (!s.object(spell.slot).is_token() || s.was_cast(spell.slot));
    // Who cast it, whoever controls it now: read before the move, which ends the memo.
    let caster = s.spell_taken_from(spell.slot).unwrap_or(entry.controller());
    if t.can(Capability::SneakWindow) && how.paid.contains(CastingKind::Sneak) {
        crate::zones::sneak_entry(s, spell, entry.controller(), &mut how);
    }
    // Cast under a permission that says it enters tapped (see CR 614.1c), read while it is still
    // the spell. With no replacement live on any object, one AND.
    how.tapped |= (s.move_replacements(spell)).any(|r| r == MoveReplacement::EntersTapped);
    let entered = Bitboard::single(spell.slot);
    event::put_batch(
        s,
        t,
        sink,
        entry.controller(),
        entered,
        Reason::Resolve,
        how,
    )?;
    if how.attacking.is_some() {
        crate::zones::leave_noncreatures(&mut Game::new(s, t, sink), entered)?;
    }
    if s.has_damage_effects()
        && let Some(permanent) = s.permanent_at(spell.slot)
    {
        s.carry_spell_shields(spell, permanent);
    }
    if t.can_either(
        Capability::ReadsConvokers,
        Capability::CastResolutionTriggers,
    ) || t.can(Capability::PaysWithObjects)
    {
        cast_memories::settle(s, t, sink, face, entry)?;
    }
    if let Some(opponent) = gift {
        casting::gift::remember(s, spell.slot, opponent)?;
    }
    if let Some(kinds) = first_cast.or_else(|| noted.then_some(L::Count::ZERO))
        && let Some(permanent) = s.permanent_at(spell.slot)
    {
        s.remember(permanent.slot(), Memo::CastThisTurn(caster, kinds))?;
    }
    Ok(())
}
