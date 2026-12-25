//! What mana does to the spell it is spent on ([`Rider`]): changes a rule about it, changes its
//! characteristics and those of the permanent it becomes, or triggers an ability.
//!
//! Implements: none. The module above declares the rules of mana that remembers.

use vellum_card::{ManaRestriction, Modification, ObjectAbility, Rider};
use vellum_kernel::Number as _;
use vellum_kernel::effects::Resolved;
use vellum_kernel::mana_memory::RestrictionId;
use vellum_kernel::reference::Spell;

use super::Paying;
use crate::card::{AbilityIx, FaceIx, Words};
use crate::continuous::{lasting, rule_change};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{
    AbilityRef, Continuous, Duration, LayerChange, ObjectRef, PendingTrigger, State, Subject,
    TriggerInfo, TriggeredAbility,
};
use crate::table::GameTable;

impl<L: Layout> Paying<L> {
    /// Whether mana under the restriction the game numbered `restriction` does something to the
    /// spell paid for beside paying for it, so that plans that spend it differ from plans that do
    /// not. A rider that names the spells it is about does nothing to any other.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the spell the mana is spent on"
    )]
    pub(in crate::mana) fn rides(
        &self,
        s: &State<L>,
        t: &GameTable,
        restriction: RestrictionId,
    ) -> bool {
        let Some(rider) = t.restriction(restriction).rider else {
            return false;
        };
        rider.spells().is_none_or(|spells| {
            (self.spell).is_some_and(|(card, face)| {
                let spell = t.def(card).face(face);
                let spelled = self.spelled(s, t, spell);
                rule_change::accepts_spelled(spells, spell, spelled.as_ref(), 0)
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
            matches!(restriction.rider, Some(Rider::Triggers { .. }))
                && (t.restriction_id(restriction)).is_some_and(|id| self.rides(s, t, id))
        })
    }
}

/// Does what `rider`, of `restriction`, says as `player` spends one mana made by the card
/// `source` on `spell` ([CR 106.6a]): "If the spell or ability creates a continuous effect or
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
    source: L::Card,
    spell: Spell<L>,
    restriction: &'static ManaRestriction,
    rider: Rider,
) -> Result<(), Full> {
    if rider
        .spells()
        .is_some_and(|spells| !spells.matches(s, t, spell.slot(), player, &Words::NONE))
    {
        return Ok(());
    }
    match rider {
        // On the spell for as long as it stays on the stack (see CR 106.6).
        Rider::Rule(rule) => {
            let id = t.rule_id(rule).expect("a rider the game numbered");
            let change = Continuous::Rule(Subject::Object(spell.into()), id);
            s.start_effect(source, change, Duration::Indefinite)?;
        }
        Rider::Gains {
            modifications,
            duration,
            ..
        } => gain(s, t, player, (source, spell), modifications, duration)?,
        Rider::Triggers { ability, .. } => {
            trigger(s, t, player, (source, spell), restriction, ability)?;
        }
        Rider::WheneverCast { ability, .. } => {
            whenever_cast(s, t, player, (source, spell), restriction, ability)?;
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
    (source, spell): (L::Card, Spell<L>),
    modifications: &'static [Modification],
    duration: vellum_card::Duration,
) -> Result<(), Full> {
    let duration = lasting(duration, player);
    for &modification in modifications {
        if let Resolved::Apply(change) =
            LayerChange::resolve(modification, t, player, &Words::NONE, &|| None)?
        {
            s.start_layer_on_spell(source, spell, change, duration)?;
        }
    }
    Ok(())
}

/// Has `ability` of the card `source`, whose mana ability is restricted by `restriction`, trigger
/// on `spell` and wait for the stack ([CR 106.6a]): "If the spell or ability creates a delayed
/// triggered ability that triggers when the mana is spent, a separate delayed triggered ability
/// is created for each mana produced." The player who spends the mana controls it. Its source is
/// a permanent of theirs that is still such a card, if there is one: the mana remembers the card
/// that made it and not the object.
///
/// [CR 106.6a]: https://yawgatog.com/resources/magic-rules/#R1066a
fn trigger<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    (source, spell): (L::Card, Spell<L>),
    restriction: &'static ManaRestriction,
    ability: AbilityIx,
) -> Result<(), Full> {
    let Some(face) = face_restricting::<L>(t, source, restriction) else {
        return Ok(());
    };
    let permanent = s
        .battlefield()
        .iter()
        .copied()
        .find(|&slot| s.controller(slot) == player && s.definition(slot).record(t).0 == source);
    let of = AbilityRef {
        source: permanent.map(|slot| s.object_ref(slot)),
        card: source,
        face,
        ability: TriggeredAbility::own(ability),
        controller: player.into(),
    };
    crate::stack::trigger::queue(s, t, triggered_on(of, player, spell))
}

/// Has `ability` of a permanent of the card `source`, whose mana ability is restricted by
/// `restriction`, trigger on `player` casting `spell` with mana of that permanent
/// ([`Rider::WheneverCast`]). It is one of the permanent's own abilities, so it triggers only if
/// `player` still controls the permanent and that still has it (see CR 113.7a, which keeps only
/// an ability that has triggered already), and once for the spell, whatever number of its mana
/// is spent (see [CR 603.2c]): "An ability triggers only once each time its trigger event occurs."
///
/// The mana remembers the card that made it and not the object, so with several such permanents,
/// as when one is a copy of another, each mana spent has the next of them trigger.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
fn whenever_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    (source, spell): (L::Card, Spell<L>),
    restriction: &'static ManaRestriction,
    ability: AbilityIx,
) -> Result<(), Full> {
    let Some(face) = face_restricting::<L>(t, source, restriction) else {
        return Ok(());
    };
    let of = |permanent| AbilityRef {
        source: Some(permanent),
        card: source,
        face,
        ability: TriggeredAbility::own(ability),
        controller: player.into(),
    };
    let object = Some(spell.into());
    let permanent = (s.battlefield().iter().copied()).find(|&slot| {
        let waits = of(s.object_ref(slot));
        s.controller(slot) == player
            && s.definition(slot).record(t) == (source, face)
            && s.abilities(t, slot)
                .any(|(id, _)| id == ObjectAbility::Own(ability))
            && !(s.triggers().iter()).any(|tr| tr.of == waits && tr.info.object == object)
    });
    let Some(slot) = permanent else {
        return Ok(());
    };
    let pending = triggered_on(of(s.object_ref(slot)), player, spell);
    crate::stack::trigger::queue_again(s, t, pending)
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
            && (mana_asked_about(t, &of)).is_some_and(|ability| of.ability == ability)
        {
            s.take_trigger(i);
        } else {
            i += 1;
        }
    }
}

/// The ability of the face `of` is on that triggers as a spell is cast with that face's mana.
fn mana_asked_about<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
) -> Option<TriggeredAbility> {
    let def = t.def(of.card);
    let (_, face) = def
        .face_ixs()
        .zip(def.faces)
        .find(|&(ix, _)| ix == of.face)?;
    face.abilities.iter().find_map(|a| match a.spend()?.rider? {
        Rider::WheneverCast { ability, .. } => Some(TriggeredAbility::own(ability)),
        Rider::Rule(_) | Rider::Gains { .. } | Rider::Triggers { .. } => None,
    })
}

/// The face of the card `source` whose mana ability is restricted by `restriction`.
fn face_restricting<L: Layout>(
    t: &GameTable,
    source: L::Card,
    restriction: &'static ManaRestriction,
) -> Option<FaceIx> {
    let def = t.def(source);
    let face = def.face_ixs().zip(def.faces).find_map(|(ix, face)| {
        (face.abilities.iter())
            .any(|a| a.spend().is_some_and(|r| std::ptr::eq(r, restriction)))
            .then_some(ix)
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
