//! Changes of damage that have the spell or permanent that began them do something
//! ([`DamageEffect::maker`](crate::state::DamageEffect::maker)): a spell deals as much damage to the
//! controller of the source ([`Rewrite::AlsoDealtToController`]), or a permanent loses counters instead
//! of the damage ([`Rewrite::RemoveCountersInstead`]).
//!
//! Implements: none. The damage module declares the rule of the order in which effects apply.

use super::{
    Applied, Candidate, Change, Damage, Key, Preventable, Prevented, rewritten, shown,
    source_controller,
};
use crate::card::Rewrite;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::event::{Dealers, Recipient};
use crate::state::{CounterKind, DamageEffectAt, ObjectRef, State};
use crate::table::GameTable;

/// The effect `at` of `rewrite` if it applies to `p`: damage to its player, from the source chosen as
/// it began if one was. A permanent that would lose counters is shown by itself, and by its card once it
/// has left.
pub(super) fn candidate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
    rewrite: Rewrite,
    p: &Damage<L>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    if p.to != Recipient::Player(at.player) || at.effect.from().is_some_and(|from| from != p.source)
    {
        return Ok(None);
    }
    let itself = (at.effect.maker())
        .and_then(|maker| s.permanent(maker))
        .map(vellum_kernel::reference::Permanent::slot);
    Ok(Some(Candidate {
        key: Key::Shield(at.timestamp),
        change: if let Rewrite::RemoveCountersInstead(kind) = rewrite {
            Change::RemoveCounters { kind }
        } else {
            Change::AlsoDealt
        },
        at: at.at,
        shown: match itself {
            Some(slot) => Some(slot),
            None => shown(s, t, at.source)?,
        },
    }))
}

/// The spell or permanent that began the effect with this timestamp.
pub(super) fn maker<L: Layout>(s: &State<L>, began: u16) -> Option<ObjectRef<L>> {
    (s.damage_effects().find(|at| at.timestamp == began)).and_then(|at| at.effect.maker())
}

/// Has the spell that began the effect `key` deal as much damage as `p` is now to the controller of the
/// source of `p`, as the one who controls it or last did (see CR 608.2h). The rest of the effects on `p`
/// change that damage no more (see CR 616.1). It meets the other effects that would apply to it, among
/// them those of the player it is dealt to, and no effect of `applied` again (see CR 614.5). It is
/// dealt at the same time as `p` and is no combat damage ([`Prevented::put`]). A source whose controller
/// has left the game leaves nobody to be dealt it. The effect ends once all that the source deals at
/// this time has met it.
pub(super) fn also_dealt<L: Layout>(
    game: &mut Game<'_, L>,
    p: &Damage<L>,
    key: Key<L::Slot>,
    counters: &mut Prevented<L>,
    applied: &Applied<L>,
) -> Result<(), Full> {
    let Key::Shield(began) = key else {
        unreachable!("an effect of the store is known by when it began")
    };
    counters.used_up(began);
    let s = game.state();
    let controller = source_controller(s, p.source).filter(|&player| s.players().contains(player));
    let (Some(spell), Some(controller)) = (maker(s, began), controller) else {
        return Ok(());
    };
    let to = Recipient::Player(controller);
    let damage = Damage {
        source: spell,
        to,
        amount: crate::combat::stacks::scale_damage::<L>(p.amount, counters.tokens()),
        dealers: Dealers::ONE,
        combat: false,
        preventable: Preventable::Yes,
        shielded: counters.shielded(to),
    };
    let before = counters.begin_aside();
    let damage = rewritten(game, damage, counters, applied.clone())?;
    counters.end_aside(before, damage);
    Ok(())
}

/// Removes as many counters of `kind` as the damage `p` from the permanent that began the effect `key`,
/// once all the damage dealt at the same time is counted. One that has left has none to remove.
pub(super) fn remove_counters<L: Layout>(
    game: &Game<'_, L>,
    p: &Damage<L>,
    key: Key<L::Slot>,
    kind: CounterKind,
    counters: &mut Prevented<L>,
) -> Result<(), Full> {
    let (Key::Shield(began), Recipient::Player(you)) = (key, p.to) else {
        unreachable!("an effect of the store on the damage to a player")
    };
    match maker(game.state(), began) {
        Some(on) => counters.remove_instead(on, you, kind, p.amount),
        None => Ok(()),
    }
}
