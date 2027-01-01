//! What mana does to the spell it is spent on ([`Rider`]): changes a rule about it, changes its
//! characteristics and those of the permanent it becomes, or triggers an ability.
//!
//! Implements: none. The module above declares the rules of mana that remembers.

use vellum_card::{Filter, ManaRestriction, Modification, ObjectAbility, Rider};
use vellum_kernel::Number as _;
use vellum_kernel::effects::Resolved;
use vellum_kernel::filter::{creature_types, subtypes_share_creature_type};
use vellum_kernel::mana_memory::{RememberedMana, RestrictionId};
use vellum_kernel::reference::Spell;

use super::Paying;
use crate::card::{AbilityIx, FaceIx, Words};
use crate::continuous::{lasting, rule_change};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::{CardId, Seat};
use crate::layout::Layout;
use crate::state::{
    AbilityRef, Continuous, Duration, GrantRef, LayerChange, ObjectRef, PendingTrigger, State,
    Subject, TriggerInfo, TriggeredAbility,
};
use crate::table::GameTable;

impl<L: Layout> Paying<L> {
    /// Whether mana under the restriction the game numbered `restriction` does something to the
    /// spell paid for beside paying for it, so that plans that spend it differ from plans that do
    /// not. A rider that names the spells it is about does nothing to any other. `words` are those
    /// of the mana's source.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the spell the mana is spent on"
    )]
    pub(in crate::mana) fn rides(
        &self,
        s: &State<L>,
        t: &GameTable,
        restriction: RestrictionId,
        words: &Words,
    ) -> bool {
        let Some(rider) = t.restriction(restriction).rider else {
            return false;
        };
        if matches!(rider, Rider::CopyPaidAction { .. }) {
            return self.spell.is_some() || self.activates;
        }
        rider.spells().is_none_or(|spells| {
            // No face says whose commander a card is.
            if spells == Filter::YOUR_COMMANDER_CARD {
                return self.casts_commander(s, true);
            }
            (self.spell).is_some_and(|(card, face)| {
                let spell = t.def(card).face(face);
                let spelled = self.spelled(s, t, spell);
                // Before the spell is on the stack, compare the face being cast with
                // the current types of either commander. Spending checks again in ride.
                let accepts = |filter| {
                    if let Filter::SharesCreatureTypeWith(other) = filter
                        && *other == Filter::YOUR_COMMANDER_CARD
                    {
                        let mine = spelled
                            .as_ref()
                            .map_or_else(|| t.face_subtypes(card, face), |cast| cast.subtypes);
                        return self.caster.is_some_and(|you| {
                            s.commanders_of(you).any(|card| {
                                let theirs = creature_types(s, t, s.permanent_of(card));
                                subtypes_share_creature_type(t, mine, theirs)
                            })
                        });
                    }
                    rule_change::accepts_through(filter, spell, spelled.as_ref(), 0, words)
                };
                if let Filter::All(parts) = spells {
                    parts.iter().copied().all(accepts)
                } else {
                    accepts(spells)
                }
            })
        })
    }

    /// Whether the spell paid for has something happen for each mana of some kind spent on it, so
    /// that a plan spending two differs from one spending one ([CR 106.6a]): "If the spell or
    /// ability creates a delayed triggered ability that triggers when the mana is spent, a
    /// separate delayed triggered ability is created for each mana produced."
    ///
    /// [CR 106.6a]: https://yawgatog.com/resources/magic-rules/#R1066a
    #[cold]
    #[inline(never)]
    pub(in crate::mana) fn counts_riders(&self, s: &State<L>, t: &GameTable) -> bool {
        t.restrictions().iter().any(|&restriction| {
            matches!(
                restriction.rider,
                Some(
                    Rider::Triggers { .. }
                        | Rider::TriggersThisTurn { .. }
                        | Rider::CopyPaidAction { .. }
                        | Rider::EntersWithCounters { .. }
                        | Rider::EntersWithCountersBy { .. }
                )
            ) && (
                // Some of the mana may name other spells than its card prints.
                s.keeps_words()
                    || (t.restriction_id(restriction))
                        .is_some_and(|id| self.rides(s, t, id, &Words::NONE))
            )
        })
    }
}

/// Does what `rider`, of `restriction`, says as `player` spends the one mana `mana` on `spell` ([CR 106.6a]): "If the spell or ability creates a continuous effect or
/// replacement effect if the mana is spent, a separate effect is created once for each mana
/// produced." The spell is judged as the mana is spent.
///
/// [CR 106.6a]: https://yawgatog.com/resources/magic-rules/#R1066a
#[cold]
#[inline(never)]
pub(super) fn ride<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    mana: &RememberedMana<L>,
    spell: Spell<L>,
    restriction: &'static ManaRestriction,
    rider: Rider,
) -> Result<(), Full> {
    let source = mana.source;
    let words = s.mana_words(mana);
    if rider
        .spells()
        .is_some_and(|spells| !spells.matches(s, t, spell.slot(), player, &words))
    {
        return Ok(());
    }
    match rider {
        // On the spell for as long as it stays on the stack (see CR 106.6).
        Rider::Rule(rule) | Rider::RuleFor { rule, .. } => {
            let id = t.rule_id(rule).expect("a rider the game numbered");
            let change = Continuous::Rule(Subject::Object(spell.into()), id);
            s.start_effect(source, change, Duration::Indefinite)?;
        }
        Rider::Gains {
            modifications,
            duration,
            ..
        } => gain(
            s,
            t,
            player,
            (source, spell, &words),
            restriction,
            modifications,
            duration,
        )?,
        Rider::Triggers { ability, .. }
        | Rider::TriggersThisTurn { ability, .. }
        | Rider::CopyPaidAction { ability } => {
            let permanent = made_by_one_of(s, t, player, source);
            let info = TriggerInfo::new(Some(spell.into()), player, L::Count::ZERO);
            trigger(s, t, (mana, permanent), restriction, ability, info)?;
        }
        // Of the very permanent that made the mana, which the spell is linked to. One that left
        // before the mana was spent has no ability on the stack that could refer to the card, unless
        // its last-known information is still kept for one.
        Rider::OfferExileOnResolution { ability, .. } => {
            let maker =
                (mana.maker).filter(|&maker| s.is_current(maker) || s.last_known(maker).is_some());
            let info = TriggerInfo::new(Some(spell.into()), player, L::Count::ZERO);
            trigger(s, t, (mana, maker), restriction, ability, info)?;
        }
        // Of the permanent and not of the mana, so any mana it made has it trigger
        // ([`whenever_cast`]).
        Rider::WheneverCast { .. } => {}
        // On the spell, which gives its permanent the counters as it enters. Each mana spent
        // starts an effect of its own.
        Rider::EntersWithCounters {
            counter, amount, ..
        } => {
            let effect = Continuous::EntersWith(spell, counter, amount.into());
            s.start_effect(source, effect, Duration::Indefinite)?;
        }
        // The same, of a number that is not settled until the spell has become cast.
        Rider::EntersWithCountersBy { .. } => {
            let id = t.restriction_id(restriction);
            let id = id.expect("a restriction the game numbered");
            let effect = Continuous::EntersWithBy(spell, id);
            s.start_effect(source, effect, Duration::Indefinite)?;
        }
    }
    Ok(())
}

/// Starts each of `modifications` on `spell`, from where it follows the permanent the spell
/// becomes (see [CR 400.7a]): "Effects from spells, activated abilities, and triggered abilities
/// that change the characteristics or controller of a permanent spell on the stack continue to
/// apply to the permanent that spell becomes."
///
/// [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
fn gain<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    (source, spell, words): (L::Card, Spell<L>, &Words),
    restriction: &'static ManaRestriction,
    modifications: &'static [Modification],
    duration: vellum_card::Duration,
) -> Result<(), Full> {
    let duration = lasting(duration, player);
    for &modification in modifications {
        // An ability is one that the face whose mana it is grants, numbered among those of the card.
        let modification = if let Modification::Grant(grant) = modification {
            let Some(face) = face_restricting::<L>(t, source, restriction) else {
                continue;
            };
            Modification::Grant(GrantRef::<L>::on_face(t, source, face, grant).grant)
        } else {
            modification
        };
        if let Resolved::Apply(change) =
            LayerChange::resolve(modification, t, player, words, &|_| None)?
        {
            s.start_layer_on_spell(source, spell, change, duration)?;
        }
    }
    Ok(())
}

/// Does what a [`Rider::CopyPaidAction`] says as `player` spends `mana` on the activated ability on
/// top of the stack: `ability` triggers on it, and names it by its place, since an ability on the
/// stack is no object ([`TriggerInfo::with_stack_entry`]).
#[cold]
#[inline(never)]
pub(super) fn ride_activation<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    mana: &RememberedMana<L>,
    restriction: &'static ManaRestriction,
    ability: AbilityIx,
) -> Result<(), Full> {
    let place = s.stack().len() - 1;
    let activated = s.stack()[place].source();
    let info = TriggerInfo::new(activated, player, L::Count::ZERO).with_stack_entry(place);
    let permanent = made_by_one_of(s, t, player, mana.source);
    trigger(s, t, (mana, permanent), restriction, ability, info)
}

/// A permanent of `player` that is the card `source`, if there is one: most mana remembers the card
/// that made it and not the object.
fn made_by_one_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Card,
) -> Option<ObjectRef<L>> {
    (s.battlefield().iter().copied())
        .find(|&slot| s.controller(slot) == player && s.definition(slot).record(t).0 == source)
        .map(|slot| s.object_ref(slot))
}

/// Has `ability` of the card that made `mana`, whose mana ability is restricted by `restriction`,
/// trigger as `info` says and wait for the stack ([CR 106.6a]): "If the spell or ability creates a
/// delayed triggered ability that triggers when the mana is spent, a separate delayed triggered
/// ability is created for each mana produced." The player who spends the mana, whom `info` names,
/// controls it. Its source is `permanent`.
///
/// [CR 106.6a]: https://yawgatog.com/resources/magic-rules/#R1066a
fn trigger<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (mana, permanent): (&RememberedMana<L>, Option<ObjectRef<L>>),
    restriction: &'static ManaRestriction,
    ability: AbilityIx,
    info: TriggerInfo<L>,
) -> Result<(), Full> {
    let source = mana.source;
    let Some(face) = face_restricting::<L>(t, source, restriction) else {
        return Ok(());
    };
    let pending = PendingTrigger {
        of: AbilityRef {
            source: permanent,
            card: source,
            face,
            ability: TriggeredAbility::own(ability),
            controller: info.player().into(),
        },
        info,
        // The mana's words, and not those that the permanent has by now.
        words: s.keeps_words().then_some(mana.words),
        batch: Default::default(),
    };
    crate::stack::trigger::queue(s, t, pending)
}

/// Has the ability of `permanent` that asks which spells were cast with its mana
/// ([`Rider::WheneverCast`]) trigger on `player` casting `spell` with mana that `permanent` made,
/// with any of its mana abilities. It is one of the permanent's own abilities, so it triggers
/// only if `player` still controls the permanent and that still has it (see CR 113.7a, which
/// keeps only an ability that has triggered already), and once for the spell, whatever number of
/// its mana is spent (see [CR 603.2c]): "An ability triggers only once each time its trigger
/// event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
pub(super) fn whenever_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    permanent: ObjectRef<L>,
    spell: Spell<L>,
) -> Result<(), Full> {
    let slot = permanent.slot;
    if !s.is_current(permanent) || s.controller(slot) != player {
        return Ok(());
    }
    let (card, face) = s.definition(slot).record(t);
    let Some((spells, ability)) = asks_about(t, card, face) else {
        return Ok(());
    };
    let of = AbilityRef {
        source: Some(permanent),
        card,
        face,
        ability: TriggeredAbility::own(ability),
        controller: player.into(),
    };
    let object = Some(spell.into());
    let has = (s.abilities(t, slot)).any(|(id, _)| id == ObjectAbility::Own(ability));
    let waits = (s.triggers().iter()).any(|tr| tr.of == of && tr.info.object == object);
    if !has || waits || !spells.matches(s, t, spell.slot(), player, &s.words_of(slot)) {
        return Ok(());
    }
    crate::stack::trigger::queue_again(s, t, triggered_on(of, player, spell))
}

/// Has no ability wait that triggered on `spell` as its cost was paid ([`whenever_cast`]) if the
/// permanent it is of has left since, as one sacrificed for another part of that cost has. Such an
/// ability triggers as the spell becomes cast, after all its costs are paid (see [CR 601.2i]): "Any
/// abilities that trigger when a spell is cast or put onto the stack trigger at this time."
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[cold]
#[inline(never)]
pub(crate) fn becomes_cast<L: Layout>(s: &mut State<L>, t: &GameTable, spell: ObjectRef<L>) {
    let mut i = 0;
    while let Some(&waiting) = s.triggers().get(i) {
        let of = waiting.of;
        let left = of.source.is_none_or(|source| !s.is_current(source));
        if left
            && waiting.info.object == Some(spell)
            && asks_about(t, of.card, of.face)
                .is_some_and(|(_, ability)| of.ability == TriggeredAbility::own(ability))
        {
            s.take_trigger(i);
        } else {
            i += 1;
        }
    }
}

/// The ability of `face` of `card` that triggers as a spell is cast with mana of a permanent with
/// that face, and the spells it is about ([`Rider::WheneverCast`]).
pub(super) fn asks_about(
    t: &GameTable,
    card: impl CardId,
    face: FaceIx,
) -> Option<(Filter, AbilityIx)> {
    let def = t.def(card);
    let (_, face) = def.face_ixs().zip(def.faces).find(|&(ix, _)| ix == face)?;
    face.abilities.iter().find_map(|a| match a.spend()?.rider? {
        Rider::WheneverCast { spells, ability } => Some((spells, ability)),
        Rider::Rule(_)
        | Rider::RuleFor { .. }
        | Rider::Gains { .. }
        | Rider::Triggers { .. }
        | Rider::TriggersThisTurn { .. }
        | Rider::CopyPaidAction { .. }
        | Rider::OfferExileOnResolution { .. }
        | Rider::EntersWithCounters { .. }
        | Rider::EntersWithCountersBy { .. } => None,
    })
}

/// The face of the card `source` whose mana ability is restricted by `restriction`, or one of whose
/// other abilities adds mana under it.
fn face_restricting<L: Layout>(
    t: &GameTable,
    source: L::Card,
    restriction: &'static ManaRestriction,
) -> Option<FaceIx> {
    let def = t.def(source);
    let face = def.face_ixs().zip(def.faces).find_map(|(ix, face)| {
        let makes = |a: &vellum_card::Ability| {
            let mut found = a.spend().is_some_and(|r| std::ptr::eq(r, restriction));
            a.restricted_mana(&mut |r| found |= std::ptr::eq(r, restriction));
            found
        };
        face.abilities.iter().any(makes).then_some(ix)
    });
    debug_assert!(
        face.is_some(),
        "the card that made the mana has the ability"
    );
    face
}

/// The ability `of`, triggered as `player` spends mana on `spell`.
fn triggered_on<L: Layout>(
    of: AbilityRef<L, TriggeredAbility>,
    player: Seat,
    spell: Spell<L>,
) -> PendingTrigger<L> {
    PendingTrigger {
        of,
        info: TriggerInfo::new(Some(spell.into()), player, L::Count::ZERO),
        words: None,
        batch: Default::default(),
    }
}
