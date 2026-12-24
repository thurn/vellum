//! What mana does to the spell it is spent on ([`Rider`]): changes a rule about it, changes its
//! characteristics and those of the permanent it becomes, or triggers an ability.
//!
//! Implements: none. The module above declares the rules of mana that remembers.

use vellum_card::{ManaRestriction, Modification, Rider};
use vellum_kernel::Number as _;
use vellum_kernel::effects::Resolved;
use vellum_kernel::mana_memory::RestrictionId;
use vellum_kernel::reference::Spell;

use super::Paying;
use crate::card::{AbilityIx, Words};
use crate::continuous::{lasting, rule_change};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{
    AbilityRef, Continuous, Duration, LayerChange, PendingTrigger, State, Subject, TriggerInfo,
    TriggeredAbility,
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
    pub(in crate::mana) fn rides(&self, t: &GameTable, restriction: RestrictionId) -> bool {
        let Some(rider) = t.restriction(restriction).rider else {
            return false;
        };
        rider.spells().is_none_or(|spells| {
            (self.spell)
                .is_some_and(|(card, face)| rule_change::accepts(spells, t.def(card).face(face), 0))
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
    pub(in crate::mana) fn counts_riders(&self, t: &GameTable) -> bool {
        t.restrictions().iter().any(|&restriction| {
            matches!(restriction.rider, Some(Rider::Triggers { .. }))
                && (t.restriction_id(restriction)).is_some_and(|id| self.rides(t, id))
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
            LayerChange::resolve(modification, t, player, &Words::NONE, || None)?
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
    let def = t.def(source);
    let face = def.face_ixs().zip(def.faces).find_map(|(ix, face)| {
        (face.abilities.iter())
            .any(|a| a.spend().is_some_and(|r| std::ptr::eq(r, restriction)))
            .then_some(ix)
    });
    let Some(face) = face else {
        debug_assert!(false, "the card that made the mana has the ability");
        return Ok(());
    };
    let permanent = s
        .battlefield()
        .iter()
        .copied()
        .find(|&slot| s.controller(slot) == player && s.definition(slot).record(t).0 == source);
    let pending = PendingTrigger {
        of: AbilityRef {
            source: permanent.map(|slot| s.object_ref(slot)),
            card: source,
            face,
            ability: TriggeredAbility::own(ability),
            controller: player.into(),
        },
        info: TriggerInfo::new(Some(spell.into()), player, L::Count::ZERO),
        words: None,
        batch: Default::default(),
    };
    crate::stack::trigger::queue(s, t, pending)
}
