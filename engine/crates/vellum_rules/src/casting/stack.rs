//! A spell's card leaving the stack, as the spell resolves or without its resolving, and the
//! keywords that change where it goes: buyback and rebound as it resolves, and aftermath
//! whenever it leaves.
//!
//! Implements: CR 702.27a, CR 702.88a, CR 702.127a

use vellum_card::Objects;
use vellum_card::definition::Shape;
use vellum_kernel::reference::Spell;
use vellum_kernel::rule_changes::RuleKind;

use crate::card::{AbilityIx, CastingOption, Castings, CostKeyword, FaceIx, Flow};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Reason, Sink};
use crate::replacement::{graveyard_replacer, redirects_resolved_spell};
use crate::state::{
    AbilityRef, Continuous, Duration, MoveReplacement, ObjectRef, StackEntry, State,
    TriggeredAbility, Zone,
};
use crate::table::{Capabilities, Capability, GameTable};

use super::{
    adventure::finish_adventure, counter_exile, exile_offer, exile_return, linked_exile,
    omen::finish_omen, plotted_spell, to_hand,
};

/// Takes a spell off the stack for an effect that moves its card to `to` without its
/// resolving: where the card goes ([`crate::replacement::exiled_instead`]), or nothing if the
/// spell is not on the stack. [`Full`] if what an ability that copies the spell needs of it
/// finds no room ([`State::take_off_stack`]).
pub(crate) fn unstack<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    spell: Spell<L>,
    to: Zone,
) -> Result<Option<Zone>, Full> {
    if s.take_off_stack(t, sink, spell)?.is_none() {
        return Ok(None);
    }
    let exiled = crate::replacement::exiled_instead(s, spell, to);
    Ok(Some(if exiled { Zone::Exile } else { to }))
}

/// Moves the card of a spell whose entry is off the stack, and which did not become a
/// permanent, to `to`, or to exile instead: the move applies the replacements on the spell
/// ([`crate::replacement::exiled_instead`]).
pub(crate) fn leave_stack<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    to: Zone,
    reason: Reason,
) -> Result<(), Full> {
    let spell = entry.spell().expect("a spell leaving the stack");
    event::move_one(s, t, sink, spell.slot, to, reason)
}

/// Puts an instant or sorcery spell that has resolved, whose entry is off the stack, where it
/// goes as the final part of its resolution (see [CR 608.2n]): "As the final part of an
/// instant or sorcery spell's resolution, the spell is put into its owner's graveyard." Only
/// a game with a card that has buyback or rebound, or whose effect says where a spell goes as it
/// resolves, reads more ([`resolved_elsewhere`]). A spell that doesn't resolve because its targets are illegal
/// (see CR 608.2b) goes to the graveyard through [`leave_stack`] instead, as one that is
/// countered does.
///
/// [CR 608.2n]: https://yawgatog.com/resources/magic-rules/#R6082n
#[inline]
pub(crate) fn finish_resolving<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
) -> Result<(), Full> {
    if t.can(Capability::RemembersCast) {
        return resolved_elsewhere(s, t, sink, entry);
    }
    leave_stack(s, t, sink, entry, Zone::Graveyard, Reason::Resolve)
}

/// [`finish_resolving`] for a resolved spell of the inset face of a card of `shape`: an
/// Adventure is exiled ([`finish_adventure`]) and an Omen is shuffled into a library
/// ([`finish_omen`]), unless an effect has it become plotted ([`plotted_spell`]), puts it into
/// a hand ([`to_hand`]), or gives it rebound ([`rebound_of`]) and its controller chooses that
/// (see CR 616.1).
#[cold]
#[inline(never)]
pub(crate) fn finish_inset<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
    shape: Shape,
) -> Result<(), Full> {
    if t.can(Capability::RemembersCast)
        && let Some(exiler) = exile_offer::accepted(s, sink, spell)?
    {
        return exile_offer::finish(s, t, sink, entry, spell, exiler);
    }
    if t.can(Capability::RemembersCast) && linked_exile::exiled(s, t, sink, entry, spell, true)? {
        return Ok(());
    }
    if t.can(Capability::RemembersCast) && exile_return::applies(s, t, sink, entry, spell, true)? {
        return exile_return::finish(s, t, sink, entry, spell);
    }
    if t.can(Capability::RemembersCast)
        && let Some(how) = counter_exile::applies(s, t, sink, entry, spell, true)?
    {
        return counter_exile::finish(s, t, sink, spell, how);
    }
    if t.can(Capability::RemembersCast) && plotted_spell::applies(s, t, sink, entry, spell, true)? {
        return plotted_spell::finish(s, t, sink, entry, spell);
    }
    if t.can(Capability::RemembersCast) && to_hand::applies(s, t, sink, entry, spell, true)? {
        return leave_stack(s, t, sink, entry, Zone::Hand, Reason::Resolve);
    }
    if t.can(Capability::RemembersCast)
        && let Some(rebound) = rebound_of(s, t, sink, entry, spell.into())?
        && plotted_spell::chosen(s, t, sink, entry, spell, rebound.source)?
    {
        if graveyard_replacement_chosen(s, t, sink, entry, spell)? {
            return leave_stack(s, t, sink, entry, Zone::Graveyard, Reason::Resolve);
        }
        return finish_rebound(s, t, sink, entry, spell.into(), rebound.ability);
    }
    if shape == Shape::Omen {
        finish_omen(s, t, sink, entry, spell)
    } else {
        finish_adventure(s, t, sink, entry, spell)
    }
}

/// [`finish_resolving`] in a game with a card that has buyback or rebound, or that has spells
/// become plotted ([`plotted_spell`]), exiled linked to a permanent ([`linked_exile`]) or go to a
/// hand ([`to_hand`]) as they resolve.
///
/// Buyback ([CR 702.27a]): "If the buyback cost was paid, put this spell into its owner's hand
/// instead of into that player's graveyard as it resolves."
///
/// Rebound ([CR 702.88a]): "If this spell was cast from your hand, instead of putting it into
/// your graveyard as it resolves, exile it and, at the beginning of your next upkeep, you may
/// cast this card from exile without paying its mana cost." The delayed ability is the first
/// rebound ability of the spell's face ([`vellum_card::Ability::rebound`]), so a second does
/// nothing more (see CR 702.88c). It carries the card the spell became in exile, which it
/// casts only if that card is still there (see CR 400.7). It is created only if the card was
/// exiled: another replacement effect may have put it elsewhere. A spell with no rebound of its
/// own may have been given it ([`gain_rebound`], [`rebounds_by_rule`]).
///
/// [CR 702.27a]: https://yawgatog.com/resources/magic-rules/#R70227a
/// [CR 702.88a]: https://yawgatog.com/resources/magic-rules/#R70288a
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the spell was cast with"
)]
fn resolved_elsewhere<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
) -> Result<(), Full> {
    let spell = entry.spell().expect("a resolved spell");
    let face = t.def(entry.card()).face(entry.face());
    let buyback = paid_buyback(entry.costs(), face);
    let rebound = rebound_of(s, t, sink, entry, spell)?;
    let another = buyback || rebound.is_some() || s.to_hand_as_resolves(spell).is_some();
    // A yes also settles which of several replacements applies (see CR 616.1): the spell then no
    // longer goes where any other says.
    if let Some(spell) = s.spell(spell)
        && let Some(exiler) = exile_offer::accepted(s, sink, spell)?
    {
        return exile_offer::finish(s, t, sink, entry, spell, exiler);
    }
    if let Some(spell) = s.spell(spell)
        && linked_exile::exiled(s, t, sink, entry, spell, another)?
    {
        return Ok(());
    }
    if let Some(spell) = s.spell(spell)
        && exile_return::applies(s, t, sink, entry, spell, another)?
    {
        return exile_return::finish(s, t, sink, entry, spell);
    }
    if let Some(spell) = s.spell(spell)
        && let Some(how) = counter_exile::applies(s, t, sink, entry, spell, another)?
    {
        return counter_exile::finish(s, t, sink, spell, how);
    }
    if let Some(spell) = s.spell(spell)
        && plotted_spell::applies(s, t, sink, entry, spell, another)?
    {
        return plotted_spell::finish(s, t, sink, entry, spell);
    }
    // Buyback's own replacement puts the spell into its owner's hand. Where its controller passes
    // over buyback for another replacement (rebound, or an effect replacing the move to the
    // graveyard), resolution continues so that replacement can apply instead (see CR 616.1).
    if buyback {
        let passed_over = match s.spell(spell) {
            Some(spell) => buyback_passed_over(s, t, sink, entry, spell, rebound)?,
            None => false,
        };
        if !passed_over {
            return leave_stack(s, t, sink, entry, Zone::Hand, Reason::Resolve);
        }
    }
    if let Some(spell) = s.spell(spell)
        && to_hand::applies(s, t, sink, entry, spell, rebound.is_some())?
    {
        return leave_stack(s, t, sink, entry, Zone::Hand, Reason::Resolve);
    }
    let Some(rebound) = rebound else {
        return leave_stack(s, t, sink, entry, Zone::Graveyard, Reason::Resolve);
    };
    if let Some(spell) = s.spell(spell)
        && graveyard_replacement_chosen(s, t, sink, entry, spell)?
    {
        return leave_stack(s, t, sink, entry, Zone::Graveyard, Reason::Resolve);
    }
    finish_rebound(s, t, sink, entry, spell, rebound.ability)
}

/// A spell's rebound replacement, and the card whose effect gave it (none when printed on the
/// spell itself).
#[derive(Copy, Clone)]
struct Rebound<L: Layout> {
    ability: TriggeredAbility,
    source: Option<L::Card>,
}

/// The rebound replacement that applies to `spell` as it resolves, if it was cast from its
/// controller's hand and has printed rebound, was given rebound by `StackEffect::GainsRebound`,
/// or has rebound from a static rule change (`Governed::GrantRebound`, see CR 702.88a).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the spell was cast with"
)]
fn rebound_of<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: ObjectRef<L>,
) -> Result<Option<Rebound<L>>, Full> {
    if s.cast_from_own(spell.slot) != Some(Zone::Hand) {
        return Ok(None);
    }
    let face = t.def(entry.card()).face(entry.face());
    if let Some(index) = face
        .abilities
        .iter()
        .position(vellum_card::Ability::is_rebound)
    {
        return Ok(Some(Rebound {
            ability: TriggeredAbility::own(AbilityIx::new(
                u8::try_from(index).expect("a face has fewer than 256 abilities"),
            )),
            source: None,
        }));
    }
    if let Some(source) = s.rebounds_as_resolves(spell) {
        return Ok(Some(Rebound {
            ability: TriggeredAbility::given_rebound(),
            source: (source != entry.card()).then_some(source),
        }));
    }
    if rebounds_by_rule(s, t, sink, spell, entry.controller())? {
        return Ok(Some(Rebound {
            ability: TriggeredAbility::given_rebound(),
            source: rebound_giver(s, t, entry.card()),
        }));
    }
    Ok(None)
}

/// The card of a permanent on the battlefield whose static ability grants rebound
/// ([`vellum_card::Governed::GrantRebound`]), if one other than `spell_card` exists.
#[cold]
#[inline(never)]
fn rebound_giver<L: Layout>(s: &State<L>, t: &GameTable, spell_card: L::Card) -> Option<L::Card> {
    s.battlefield().iter().find_map(|&permanent| {
        let card = s.definition(permanent).record(t).0;
        let grants = card != spell_card
            && s.abilities(t, permanent).any(|(_, a)| {
                a.rule()
                    .is_some_and(|r| matches!(r.what, vellum_card::Governed::GrantRebound(_)))
            });
        grants.then_some(card)
    })
}

/// Exiles `spell` for rebound and creates its delayed triggered ability to cast the card from
/// exile at the beginning of its controller's next upkeep (see CR 702.88a).
#[cold]
#[inline(never)]
fn finish_rebound<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: ObjectRef<L>,
    ability: TriggeredAbility,
) -> Result<(), Full> {
    leave_stack(s, t, sink, entry, Zone::Exile, Reason::Resolve)?;
    if s.object(spell.slot).zone() != Zone::Exile {
        return Ok(());
    }
    let card = s.object_ref(spell.slot);
    let of = AbilityRef {
        source: Some(card),
        card: entry.card(),
        face: entry.face(),
        ability,
        controller: entry.controller().into(),
    };
    s.delay_trigger(
        sink,
        of,
        L::Count::default(),
        crate::bitboard::Bitboard::single(spell.slot),
        None,
    )
}

/// Whether the controller of `spell`, whose buyback was paid, passes over buyback for another
/// replacement of its move to the graveyard: rebound, or an effect such as "exile it instead"
/// (see CR 616.1): "If two or more replacement and/or prevention effects are attempting to modify
/// the way an event affects an object or player, the affected object’s controller (or its owner
/// if it has no controller) or the affected player chooses one to apply". Asked only where there
/// is another.
#[cold]
#[inline(never)]
fn buyback_passed_over<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
    rebound: Option<Rebound<L>>,
) -> Result<bool, Full> {
    if let Some(rebound) = rebound {
        return plotted_spell::chosen(s, t, sink, entry, spell, rebound.source);
    }
    graveyard_replacement_chosen(s, t, sink, entry, spell)
}

/// Whether the controller of `spell` chooses another replacement of its move to the graveyard
/// (such as "exile it instead") over the spell's buyback or rebound (see CR 616.1). Asked only
/// where such a replacement applies.
#[cold]
#[inline(never)]
fn graveyard_replacement_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    entry: &StackEntry<L>,
    spell: Spell<L>,
) -> Result<bool, Full> {
    if !redirects_resolved_spell(s, t, sink, spell)? {
        return Ok(false);
    }
    // A permission that no card is known for records the spell's own card, and another copy of it
    // must not be shown as the other answer.
    let source = s
        .exiles_instead_of_graveyard(spell.into())
        .filter(|&source| source != entry.card())
        .or_else(|| graveyard_replacer(s, t, spell.slot()));
    plotted_spell::chosen(s, t, sink, entry, spell, source)
}

/// Whether a permanent gives rebound to `spell`, which `controller` controls, now that its
/// instructions have been followed ([`vellum_card::Governed::GrantRebound`]). What the spell itself
/// moved counts: "instant and sorcery spells you control have rebound" must be on the battlefield
/// as the spell finishes resolving, so the static abilities are worked out again first.
fn rebounds_by_rule<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    spell: ObjectRef<L>,
    controller: Seat,
) -> Result<bool, Full> {
    if t.rules_of(RuleKind::GrantRebound).is_empty() {
        return Ok(false);
    }
    crate::continuous::layers::refresh(s, t, sink)?;
    Ok(s.is_given_rebound(t, spell.slot, controller))
}

/// [`StackEffect::GainsRebound`](vellum_card::StackEffect::GainsRebound): gives rebound to each of
/// `spells` still on the stack, which [`resolved_elsewhere`] reads as the spell resolves. A spell
/// given it twice has one entry of it that matters (see [CR 702.88c]): "Multiple instances of
/// rebound
/// on the same spell are redundant."
///
/// [CR 702.88c]: https://yawgatog.com/resources/magic-rules/#R70288c
#[cold]
#[inline(never)]
pub(crate) fn gain_rebound<L: Layout>(run: &mut Run<'_, '_, L>, spells: Objects) -> Flow {
    run.carry_out_or_nothing(None)?;
    let spells = run.scene().objects(spells);
    let source = run.resolution().entry.card();
    for &slot in run.in_game_order(spells)?.iter() {
        if run.state().spell_stack_position(slot).is_none() {
            continue;
        }
        let spell = run.state().object_ref(slot);
        let rebound = Continuous::Move(spell, MoveReplacement::Rebound);
        run.game()
            .state
            .start_effect(source, rebound, Duration::Indefinite)?;
        run.count_as_done();
    }
    Ok(())
}

/// Whether `costs`, the casting options a spell of `face` was cast with, include one that
/// `is` accepts.
fn paid(costs: Castings, face: &vellum_card::Face, is: impl Fn(CastingOption) -> bool) -> bool {
    !costs.is_empty() && costs.listed(face).any(is)
}

/// Whether the buyback cost of the spell of `entry` was paid. It may then ask, as it resolves,
/// which replacement of its move applies ([`buyback_passed_over`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the spell was cast with"
)]
pub(crate) fn buyback_paid<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    entry.spell().is_some() && paid_buyback(entry.costs(), t.def(entry.card()).face(entry.face()))
}

/// Whether `entry` is a spell cast from hand that may have rebound as it resolves, so its
/// controller may be asked which replacement of where it goes applies (see CR 616.1).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the spell was cast with"
)]
pub(crate) fn rebound_may_ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> bool {
    let Some(spell) = entry.spell() else {
        return false;
    };
    if s.cast_from_own(spell.slot) != Some(Zone::Hand) {
        return false;
    }
    !t.rules_of(RuleKind::GrantRebound).is_empty()
        || s.rebounds_as_resolves(spell).is_some()
        || (t.def(entry.card()).face(entry.face()).abilities)
            .iter()
            .any(vellum_card::Ability::is_rebound)
}

fn paid_buyback(costs: Castings, face: &vellum_card::Face) -> bool {
    paid(costs, face, |option| {
        matches!(
            option,
            CastingOption::Buyback(_) | CastingOption::BuybackParts { .. }
        )
    })
}

/// Remembers on a spell just put on the stack the zone it was cast `from`
/// ([`State::cast_from`]): every spell in a game with a card that asks it of a permanent ("if
/// you cast it from your hand"), since a permanent may enter as a copy of that card, and
/// otherwise a spell whose own face asks, as rebound's "if this spell was cast from your hand"
/// does (see CR 702.88a). Only a game with a card that remembers casts reads the face.
#[inline]
pub(super) fn remember_cast_from<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    spell: Spell<L>,
    face: FaceIx,
    card: L::Card,
    from: Zone,
) -> Result<(), Full> {
    if t.can_any(
        const { Capabilities::any_of([Capability::RemembersCast, Capability::RemembersCastZone]) },
    ) {
        remember_zone(s, t, spell, face, card, from)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
fn remember_zone<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    spell: Spell<L>,
    face: FaceIx,
    card: L::Card,
    from: Zone,
) -> Result<(), Full> {
    let face = t.def(card).face(face);
    if t.can(Capability::RemembersCastZone)
        || face.abilities.iter().any(vellum_card::Ability::is_rebound)
    {
        s.remember(spell.slot(), crate::state::Memo::CastFrom(from))?;
    }
    Ok(())
}

/// Starts on `spell`, just cast from a graveyard with an option of its own face
/// ([`CastingOption::from_graveyard`]), what that option does as the spell leaves the stack.
///
/// The aftermath half of a split card ([CR 702.127a]): "If this spell was cast from a
/// graveyard, exile it instead of putting it anywhere else any time it would leave the stack."
/// The half is cast from a graveyard only with its aftermath option, so the spell cast with
/// it is the one cast from a graveyard. Its replacement is kept as an Effects-store entry on
/// the spell, as a paid flashback cost's is ([`crate::keywords::flashback::begin_printed`]),
/// so the spell is exiled whether it resolves, is countered or is moved by an effect.
///
/// A disturbed back face has the replacement its face prints ([`super::disturb::begin`]).
///
/// [CR 702.127a]: https://yawgatog.com/resources/magic-rules/#R702127a
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn begin_graveyard_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    spell: Spell<L>,
    card: L::Card,
    face: FaceIx,
    costs: Castings,
) -> Result<(), Full> {
    let cast_face = t.def(card).face(face);
    // Jump-start's, harmonize's and beam me up's exile is the same replacement (see CR 702.133a,
    // see CR 702.180a and see CR 702.196a), started for the keyed or reduced way whose table says it exiles its spell
    // ([`super::keyed`], [`super::reduced`]).
    if costs.paid(cast_face, t.keyed_grants()).any(|option| {
        matches!(option, CastingOption::Aftermath)
            || (option.cost_keyword()).is_some_and(CostKeyword::exiles_on_leave)
            || matches!(option, CastingOption::Reduced { keyword, .. } if keyword.exiles_on_leave())
    }) {
        let goes = Continuous::Move(spell.into(), MoveReplacement::ExileInsteadOfLeaving);
        return s.start_effect(card, goes, Duration::Indefinite);
    }
    // "If you cast this card this way and it would be put into your graveyard, exile it instead"
    // (see CR 614.1a).
    if (costs.paid(cast_face, t.keyed_grants())).any(|option| {
        matches!(
            option,
            CastingOption::FromGraveyardAltExiled { .. }
                | CastingOption::FromGraveyardExiled { .. }
        )
    }) {
        let goes = Continuous::Move(spell.into(), MoveReplacement::ExileInsteadOfGraveyard);
        return s.start_effect(card, goes, Duration::Indefinite);
    }
    if face != FaceIx::FRONT {
        super::disturb::begin(s, spell, card, cast_face)?;
    }
    Ok(())
}
