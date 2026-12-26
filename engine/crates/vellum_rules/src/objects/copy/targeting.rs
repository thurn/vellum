//! A copy whose targets the effect names, where [`vellum_card::StackEffect::CopyTargeting`]
//! says "Copy that spell. The copy targets [this]".
//!
//! Implements: none. Applies the parent module's rules to a copy with its targets given.

use vellum_card::{Amount, ModePicks, Objects};

use super::{Copies, departed_original, refuses_copies};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::state::{Shares, StackEntry, StackItem, Target, TargetPlace};
use crate::table::Capability;

/// The one copy of the spell `of` names, targeting the permanent `to` names, put on the stack
/// by the ability's controller. It is the spell that made the ability trigger, as it is on the
/// stack or else as it last was there (see CR 608.2h). The new targets must be legal
/// ([CR 707.10c]): "If the player chooses to change some or all of the targets, the new targets
/// must be legal." With no such permanent, or one the copy can't target, nothing is copied. The
/// outcome is the copy.
///
/// [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: Objects,
    to: Objects,
) -> Result<Outcome<L>, Stop> {
    let mut named = run.permanents(to);
    let Some(becomes) = run.state().next_permanent(&mut named) else {
        return Ok(Outcome::NOTHING);
    };
    let becomes = becomes.slot();
    let spells = run.scene().objects(of);
    let on_stack = (run.state().stack().iter().enumerate())
        .find(|(_, entry)| (entry.spell()).is_some_and(|spell| spells.contains(spell.slot)))
        .map(|(place, entry)| (place, entry.clone()));
    let divides = run.game().table.can(Capability::DividesDamage);
    let (original, what, modes, shares) = if let Some((place, entry)) = on_stack {
        let slot = entry.spell().expect("a spell's entry").slot;
        let modes = if run.game().table.can(Capability::ModalSpells) {
            run.state().spell_modes(slot)
        } else {
            ModePicks::default()
        };
        let shares = if divides {
            run.state().stack_shares(place)
        } else {
            Shares::default()
        };
        (entry, run.state().copiable(slot), modes, shares)
    } else if let Some(row) = departed_original(run, of).filter(|row| row.entry.spell().is_some()) {
        (row.entry, row.copiable, row.modes, row.damage_shares)
    } else {
        return Ok(Outcome::NOTHING);
    };
    if refuses_copies(run.game().table, &original) || original.targets.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let controller = run.resolution().entry.controller();
    let t = run.game().table;
    let mut probe: StackEntry<L> = original.clone();
    probe.item = StackItem::Spell {
        object: crate::state::ObjectRef::default(),
        controller,
        card: original.card(),
        face: original.face(),
        costs: original.costs(),
        paid: original.paid(),
    };
    let Some(ability) = probe.ability_in(t) else {
        return Ok(Outcome::NOTHING);
    };
    let qualities = (t.can(Capability::Hexproof)).then(|| (what.colors(t), what.types(t)));
    for i in 0..probe.targets.len() {
        let spec = probe.targets.as_slice()[i].spec();
        let declaration = if let Some(modal) = ability.modes() {
            let (mode, local) = modal.target(modes, spec).expect("a chosen mode's target");
            &mode.targets[local.index()]
        } else if let Some(declaration) = ability.targets().get(spec.index()) {
            declaration
        } else {
            return Ok(Outcome::NOTHING);
        };
        let s = run.state();
        let legal = casting::new_targets(
            s,
            t,
            &probe,
            declaration,
            TargetPlace::new(i),
            casting::Itself::copy(true, qualities).naming_triggered_on(&probe),
            i,
        );
        if !legal.objects.contains(becomes) {
            return Ok(Outcome::NOTHING);
        }
    }
    // One token of a stack of like tokens, so that the copy acts on that one alone.
    let (game, _) = run.resolving();
    let becomes = crate::zones::tokens::stack::split_one(game.state, game.sink, becomes)?;
    let becomes = game.state.object_ref(becomes);
    for i in 0..probe.targets.len() {
        let spec = probe.targets.as_slice()[i].spec();
        probe.targets.as_mut_slice()[i] = Target::object(spec, becomes);
    }
    let mut retargeted = original;
    retargeted.targets = probe.targets;
    let copies = Copies {
        count: run.scene().amount(Amount::Fixed(1))?,
        controller,
        addition: None,
        loyalty: None,
        words: run.state().entry_words(&run.resolution().entry),
        new_targets: false,
    };
    let mut made = Bitboard::EMPTY;
    copies.make(run, &retargeted, what, modes, &shares, &mut made)?;
    Ok(Outcome::acted_on(run.state(), made))
}
