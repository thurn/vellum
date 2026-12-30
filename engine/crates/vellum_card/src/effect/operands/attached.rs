//! The operands of what names both players and permanents: who is dealt damage, and what a card
//! returns to the battlefield attached to.

use super::Operands;
use crate::continuous::{DamageMatch, Rewrite};
use crate::effect::{Objects, Players, Recipients, TransformedAttached};
use crate::index::SpecIx;

/// The target of each spec that a [`Recipients::TargetAndCreatures`] may name, as a player and as
/// a permanent, for the operands to borrow. A definition that names a later spec does not compile.
pub(super) const EITHER_TARGET: &[(Players, Objects); 4] = &[
    either_target(0),
    either_target(1),
    either_target(2),
    either_target(3),
];

/// The player and permanent operands of a target-and-creatures damage effect.
pub(super) const fn target_and_creatures<'a>(spec: SpecIx) -> Operands<'a> {
    let (player, permanent) = &EITHER_TARGET[spec.index()];
    Operands::of_players(player).objects(permanent)
}

const fn either_target(spec: u8) -> (Players, Objects) {
    let spec = SpecIx::new(spec);
    (Players::Target(spec), Objects::Target(spec))
}

/// The operands of an [`crate::Effect::ReplaceDamage`]: whom the damage it changes is dealt to, or
/// what is dealt it instead by a [`Rewrite::RedirectNext`] or a [`Rewrite::RedirectNextEvent`],
/// whose damage is to "you" or the permanent with the ability or dealt by that permanent, and the
/// filter of its sources, or the permanents whose next damage a [`Rewrite::MultiplyNext`]
/// multiplies. The permanents of the former are the same player's, or of a kind that
/// asks only what they are, as the definition check requires, so no filter of theirs is listed. The
/// permanent that a [`Rewrite::DestroyInsteadOnce`] destroys is listed.
pub(super) const fn replaced_damage<'a>(
    matching: &'a DamageMatch,
    rewrite: &'a Rewrite,
) -> Operands<'a> {
    // The damage to one target or the enchanted creature that is dealt elsewhere names both.
    let dealt = if let (
        Rewrite::RedirectNext { to, .. },
        Some(Recipients::Permanents(from @ (Objects::Target(_) | Objects::AttachedTo))),
    ) = (rewrite, &matching.to)
    {
        if let Recipients::Permanents(to) = to {
            Operands {
                to: Some(to),
                ..Operands::of_objects(from)
            }
        } else {
            Operands {
                to: Some(from),
                ..to.operands()
            }
        }
    } else if let (
        Rewrite::RedirectNext {
            to: Recipients::Permanents(to),
            ..
        },
        Some(from @ Recipients::Both(Players::Target(_), Objects::Target(_))),
    ) = (rewrite, &matching.to)
    {
        // The damage to a target that may be a player, dealt to a permanent.
        Operands {
            to: Some(to),
            ..from.operands()
        }
    } else if let Rewrite::RedirectNext { to, .. } | Rewrite::RedirectNextEvent { to, .. } = rewrite
    {
        to.operands()
    } else if let Rewrite::RedirectAllFrom { to } = rewrite {
        let base = if let Some(Recipients::Permanents(from)) = &matching.to {
            Operands::of_objects(from)
        } else {
            Operands::NONE
        };
        Operands {
            to: Some(to),
            ..base
        }
    } else if let Rewrite::MultiplyNext { by, .. } = rewrite {
        Operands::of_objects(by)
    } else if let (Rewrite::DestroyInsteadOnce, Some(Recipients::Permanents(destroyed))) =
        (rewrite, &matching.to)
    {
        Operands::of_objects(destroyed)
    } else if let Some(
        Recipients::Players(players)
        | Recipients::Both(players, _)
        | Recipients::PlayersWho(players, _),
    ) = &matching.to
    {
        Operands::of_players(players)
    } else {
        Operands::NONE
    };
    dealt.filter(Some(&matching.source))
}

impl Recipients {
    /// The players and the permanents it names.
    pub const fn operands(&self) -> Operands<'_> {
        match self {
            Recipients::Players(players) => Operands::of_players(players),
            Recipients::Permanents(objects) | Recipients::AttackedBy(objects) => {
                Operands::of_objects(objects)
            }
            Recipients::Both(players, objects) => Operands::of_players(players).objects(objects),
            Recipients::PlayersWho(players, condition) => Operands {
                condition: Some(condition),
                ..Operands::of_players(players)
            },
            Recipients::TargetAndCreatures(spec) => {
                let (player, permanent) = &EITHER_TARGET[spec.index()];
                Operands::of_players(player).objects(permanent)
            }
            Recipients::RandomOpponent => Operands::NONE,
        }
    }
}

impl TransformedAttached {
    /// The cards, whose control they enter under, and the host.
    pub(super) const fn operands(&self) -> Operands<'_> {
        let host = self.to.operands();
        Operands {
            others: Some(&self.under),
            objects: Some(&self.cards),
            to: host.objects,
            ..host
        }
    }
}

impl crate::effect::LibraryPosition {
    /// The expressions of putting `objects` here: the cards, and the count of those above them.
    pub(super) const fn operands<'a>(
        &'a self,
        objects: &'a crate::effect::Objects,
    ) -> Operands<'a> {
        let operands = Operands::of_objects(objects);
        if let Self::Below(count) = self {
            return operands.amount(count);
        }
        operands
    }
}
