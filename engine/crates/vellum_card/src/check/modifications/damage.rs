//! Checks lasting changes to damage and the recipients they can name.

use super::{
    Checked, Duration, Malformed, Objects, Recipients, Scope, Zone, about_that_player,
    about_the_object,
};
#[cfg(doc)]
use crate::Effect;
use crate::{Filter, Players};

impl Scope<'_> {
    /// An [`Effect::ReplaceDamage`], "[duration], if a source would deal damage to that player or
    /// a permanent that player controls, it deals double that damage instead": a replacement
    /// effect (see CR 614.1a) about one player, fixed as the instruction resolves.
    /// [`crate::DamageMatch::to`] is [`Players::ThatPlayer`] ([`about_that_player`]), with or
    /// without the permanents that player controls when damage would be dealt, or `None` for any
    /// permanent or player, or every player and the permanents of a kind
    /// ([`crate::DamageMatch::players_and_kind`]), and the end is one that no object bounds. An amount
    /// ([`crate::Rewrite::PlusAmount`]) is read once, as it resolves (see CR 611.2d). Or it deals
    /// the damage to permanents of a kind to the one chosen just before instead
    /// ([`crate::Rewrite::DealtTo`] of [`Objects::Those`]; see CR 614.9), or the damage to this
    /// permanent to a target, or the next few damage
    /// to you and your permanents, to this permanent or to a target, to one target
    /// ([`crate::Rewrite::RedirectNext`]), or all damage from a chosen source to a target to
    /// another target or to this permanent ([`crate::Rewrite::RedirectAllFrom`]), or the
    /// damage of the next event ([`crate::Rewrite::RedirectNextEvent`]), or that of the next spell to
    /// its controller ([`crate::Rewrite::RedirectNextToController`]). Or it makes all damage one
    /// amount ([`crate::Rewrite::SetDamage`]), or multiplies the next damage of a permanent
    /// ([`crate::Rewrite::MultiplyNext`]), or the combat damage to the permanents of a kind. Or the
    /// ability's source deals the next damage from a chosen source to that source's controller too
    /// ([`crate::Rewrite::AlsoDealtToController`]), or loses counters instead of damage to you
    /// ([`crate::Rewrite::RemoveCountersInstead`]).
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other rewrite changes something else than how much damage is dealt"
    )]
    pub(in crate::check) const fn lasting_damage(
        self,
        matching: &crate::DamageMatch,
        rewrite: &crate::Rewrite,
        duration: Duration,
    ) -> Checked {
        if !matches!(
            duration,
            Duration::EndOfTurn
                | Duration::UntilYourNextTurn
                | Duration::UntilYourNextEndStep
                | Duration::UntilYourNextUpkeep
                | Duration::EndOfYourNextTurn
                | Duration::Indefinite
        ) {
            return Err(Malformed::WhileSource);
        }
        // Nor does its reader pass the source that a "spell that targets" filter compares with.
        if matching.source.reads_spell_targets() {
            return Err(Malformed::SpellTargets);
        }
        // A resolved effect has no permanent whose band it could ask about.
        if super::super::banded::matching(matching) {
            return Err(super::super::scope::BANDED_ELSEWHERE);
        }
        // "All damage that would be dealt to creatures you control is dealt to that creature
        // instead": the creature chosen earlier in the resolution.
        // "All damage that would be dealt this turn to you and permanents you control is dealt
        // to enchanted creature instead": the creature enchanted as the instruction resolves. Or
        // "... is dealt to the chosen permanent instead": the one chosen. Or "all combat damage
        // that would be dealt to you ... is dealt to this creature instead", or "... to target
        // attacking creature instead". Or "all damage that would be dealt to it this turn is dealt
        // to target creature instead", of the permanent with the ability.
        if let crate::Rewrite::DealtTo(to) = rewrite {
            return dealt_to(matching, to, duration);
        }
        if let crate::Rewrite::RedirectAllToController = rewrite {
            return all_to_controller(matching, duration);
        }
        if let crate::Rewrite::DealtToPlayer(whom) = rewrite {
            return dealt_to_player(matching, *whom, duration);
        }
        // "All damage that would be dealt this turn to target creature you control by a source of
        // your choice is dealt to another target creature instead", or "... is dealt to this creature
        // instead".
        if let crate::Rewrite::RedirectAllFrom { to } = rewrite {
            return if matches!(duration, Duration::EndOfTurn)
                && matches!(
                    matching.to,
                    Some(Recipients::Permanents(Objects::Target(_)))
                )
                && matches!(to, Objects::Target(_) | Objects::This)
            {
                Ok(())
            } else {
                Err(Malformed::NotYet(
                    "a redirection of all damage from a chosen source other than from a target to another or to this permanent this turn",
                ))
            };
        }
        // "If damage would be dealt to any creature, you may have that damage dealt to you instead."
        if let crate::Rewrite::MayBeDealtToYou = rewrite {
            return offered(matching);
        }
        if let crate::Rewrite::RedirectNextEvent { to, choose_source } = rewrite {
            return next_event(matching, to, *choose_source, duration);
        }
        // "The next time damage would be dealt to target creature this turn, destroy that creature
        // instead."
        if let crate::Rewrite::DestroyInsteadOnce = rewrite {
            return if matches!(duration, Duration::EndOfTurn)
                && matches!(
                    matching.to,
                    Some(Recipients::Permanents(Objects::Target(_)))
                ) {
                Ok(())
            } else {
                Err(Malformed::NotYet(
                    "the destruction of anything but a target instead of the next damage to it this turn",
                ))
            };
        }
        if let crate::Rewrite::RedirectNext { amount, to, .. } = rewrite {
            return next_damage(matching, *amount, to);
        }
        if matches!(
            rewrite,
            crate::Rewrite::RedirectNextToController { .. }
                | crate::Rewrite::AlsoDealtToController
                | crate::Rewrite::RemoveCountersInstead(_)
                | crate::Rewrite::MultiplyNext { .. }
        ) {
            return next_time(matching, rewrite, duration);
        }
        // "If a creature would deal combat damage to a creature this turn, it deals double that
        // damage to that creature instead."
        if let Some(Recipients::Permanents(_)) = matching.to {
            return multiplied_among_permanents(matching, rewrite);
        }
        let of_a_kind = match matching.players_and_kind() {
            Some(filter) => about_the_object(&filter, false),
            None => false,
        };
        if matching.to.is_some()
            && !about_that_player(matching)
            && !of_a_kind
            && !to_each_opponent(matching)
        {
            return Err(Malformed::NotYet(
                "a lasting change of damage to anything but that player, any permanent or player, or a player or a permanent of a kind",
            ));
        }
        match rewrite {
            crate::Rewrite::Multiply(2..) | crate::Rewrite::Plus(1..) => Ok(()),
            // One that changes damage to anything outlasts its controller's leaving the game, so its
            // filter must not say "you".
            crate::Rewrite::SetDamage(1..)
                if matching.to.is_none() && matches!(matching.source, Filter::Any) =>
            {
                Ok(())
            }
            crate::Rewrite::PlusAmount(amount) => self.amount(amount),
            _ => Err(Malformed::NotYet(
                "a lasting change of damage other than more damage, or a set amount from any source to anything",
            )),
        }
    }
}

/// Whether `matching` is damage to each opponent, or to each opponent or a permanent that opponent
/// controls. Each opponent gets an effect of their own, about them and what they control.
const fn to_each_opponent(matching: &crate::DamageMatch) -> bool {
    matches!(
        matching.to,
        Some(
            Recipients::Players(Players::EachOpponent)
                | Recipients::Both(
                    Players::EachOpponent,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Whose(&Players::EachOpponent),
                    }
                )
        )
    )
}

/// "All combat damage that would be dealt to you this turn by target unblocked creature is dealt to
/// its controller instead", or "all damage that would be dealt this turn by target sorcery spell is
/// dealt to that spell's controller instead", whoever or whatever it would be dealt to.
const fn all_to_controller(matching: &crate::DamageMatch, duration: Duration) -> Checked {
    if matches!(duration, Duration::EndOfTurn)
        && matches!(matching.to, None | Some(Recipients::Players(Players::You)))
        && matches!(matching.source, Filter::OneOf(Objects::Target(_)))
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "a redirection of all damage to its source's controller other than of a target's damage to you, or of all its damage, this turn",
        ))
    }
}

/// "All damage that would be dealt to target creature this turn is dealt to you instead."
const fn dealt_to_player(
    matching: &crate::DamageMatch,
    whom: Players,
    duration: Duration,
) -> Checked {
    if matches!(duration, Duration::EndOfTurn)
        && matches!(whom, Players::You)
        && matches!(
            matching.to,
            Some(Recipients::Permanents(Objects::Target(_)))
        )
        && matches!(matching.source, Filter::Any)
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "a redirection of damage to a player other than of all damage to a target to you this turn",
        ))
    }
}

/// All of the damage dealt to `to` instead: to a target or the permanent chosen before, to the enchanted
/// creature, or to this permanent.
const fn dealt_to(matching: &crate::DamageMatch, to: &Objects, duration: Duration) -> Checked {
    if (matches!(to, Objects::Those | Objects::Target(_))
        && (to_permanents_of_a_kind(matching) || to_you_and_yours(matching)))
        || (matches!(to, Objects::AttachedTo) && to_you_and_yours(matching))
        || (matches!(to, Objects::This | Objects::Target(_))
            && matches!(matching.to, Some(Recipients::Players(Players::You))))
        || (matches!(to, Objects::Target(_))
            && matches!(duration, Duration::EndOfTurn)
            && matches!(matching.to, Some(Recipients::Permanents(Objects::This))))
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "a lasting redirection of damage other than of permanents of a kind to those chosen, of yours to this creature or a target, or of this permanent to a target this turn",
        ))
    }
}

/// "The next 2 damage that a source of your choice would deal to you and/or permanents you
/// control this turn is dealt to any target instead", or "The next 1 damage that would be dealt to
/// this creature this turn is dealt to target creature instead", or "The next 1 damage that would be
/// dealt to target creature, planeswalker, or player this turn is dealt to this creature instead."
const fn next_damage(
    matching: &crate::DamageMatch,
    amount: crate::RedirectedAmount,
    to: &Recipients,
) -> Checked {
    let to_a_target = matches!(
        matching.to,
        Some(
            Recipients::Permanents(Objects::Target(_))
                | Recipients::Both(Players::Target(_), Objects::Target(_))
        )
    );
    let about = to_you_and_yours(matching)
        || to_a_target
        || matches!(
            matching.to,
            Some(Recipients::Permanents(Objects::This | Objects::AttachedTo))
        );
    let instead = matches!(
        to,
        Recipients::Players(Players::You | Players::Target(_))
            | Recipients::Permanents(Objects::Target(_))
            | Recipients::Both(Players::Target(_), Objects::Target(_))
    ) || to_a_target && matches!(to, Recipients::Permanents(Objects::This))
        // "... that would be dealt to this creature is dealt to its owner instead".
        || matches!(to, Recipients::Players(Players::OwnerOf(Objects::This)));
    if !matches!(amount, crate::RedirectedAmount::Fixed(0)) && about && instead {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "a redirection of the next damage other than from you and permanents you control, one permanent or a target, to you, its owner or a target, or from a target to this permanent",
        ))
    }
}

/// Whether a player may be dealt the damage `matching` is about instead: that to permanents of a kind.
const fn offered(matching: &crate::DamageMatch) -> Checked {
    if to_permanents_of_a_kind(matching) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "damage that you may have dealt to you instead of to anything but permanents of a kind",
        ))
    }
}

/// "The next time a source of your choice would deal damage to you this turn", "the next time damage
/// would be dealt to this creature and/or you this turn" or "the next time it would deal combat
/// damage this turn", dealt to you, this permanent or one target instead.
const fn next_event(
    matching: &crate::DamageMatch,
    to: &Recipients,
    choose_source: bool,
    duration: Duration,
) -> Checked {
    let about = match (&matching.to, choose_source) {
        // "... to you", or "... to target creature".
        (
            Some(Recipients::Players(Players::You) | Recipients::Permanents(Objects::Target(_))),
            true,
        ) => true,
        (Some(Recipients::Both(Players::You, Objects::This)), false) => {
            matches!(matching.source, crate::Filter::Any)
        }
        // "... to this creature", from anything, or "the next time that creature would deal
        // combat damage to this creature", of a target that is dealt it instead.
        (Some(Recipients::Permanents(Objects::This)), false) => {
            matches!(matching.source, crate::Filter::Any)
                || matches!(
                    (&matching.source, to),
                    (
                        crate::Filter::OneOf(Objects::Target(_)),
                        Recipients::Permanents(Objects::Target(_))
                    )
                )
        }
        // "The next time this creature would deal combat damage ...", to anything or to an
        // opponent.
        (None | Some(Recipients::Players(Players::EachOpponent)), false) => {
            matches!(matching.source, crate::Filter::OneOf(Objects::This))
        }
        // "The next time a source of your choice would deal damage this turn".
        (None, true) => matches!(matching.source, crate::Filter::Any),
        _ => false,
    };
    let instead = matches!(
        to,
        Recipients::Players(Players::You | Players::Target(_))
            | Recipients::Permanents(Objects::This | Objects::Target(_))
            | Recipients::Both(Players::Target(_), Objects::Target(_))
    );
    if about && instead && matches!(duration, Duration::EndOfTurn) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "a redirection of the next damage event this turn other than from you, from you and this permanent, from a target, or by this permanent to anything or to an opponent, to you, this permanent or a target",
        ))
    }
}

/// A change of the damage of one event this turn, which uses it up.
const fn next_time(
    matching: &crate::DamageMatch,
    rewrite: &crate::Rewrite,
    duration: Duration,
) -> Checked {
    // "The next time an instant or sorcery spell would deal damage to you this turn, that spell
    // deals that damage to its controller instead."
    if let crate::Rewrite::RedirectNextToController {
        choose_source: true,
    } = rewrite
    {
        // "The next time a source of your choice would deal damage this turn, that damage is dealt to
        // that source's controller instead."
        return if matches!(duration, Duration::EndOfTurn)
            && matching.to.is_none()
            && matching.combat.is_none()
            && matches!(matching.source, Filter::Any)
        {
            Ok(())
        } else {
            Err(Malformed::NotYet(
                "a redirection of the next damage of a chosen source to its controller other than of any source, from anything, this turn",
            ))
        };
    }
    if matches!(
        rewrite,
        crate::Rewrite::AlsoDealtToController | crate::Rewrite::RemoveCountersInstead(_)
    ) {
        let this_turn = matches!(duration, Duration::EndOfTurn);
        return if (this_turn || matches!(rewrite, crate::Rewrite::RemoveCountersInstead(_)))
            && matches!(matching.to, Some(Recipients::Players(Players::You)))
            && matching.combat.is_none()
            && matches!(matching.source, Filter::Any)
        {
            Ok(())
        } else {
            Err(Malformed::NotYet(
                "damage dealt to its source's controller too, or counters removed instead of it, other than of any damage to you",
            ))
        };
    }
    if matches!(rewrite, crate::Rewrite::RedirectNextToController { .. }) {
        return if matches!(duration, Duration::EndOfTurn)
            && matches!(matching.to, Some(Recipients::Players(Players::You)))
            && matches!(
                matching.source,
                Filter::All([Filter::Types(_), Filter::InZone(Zone::Stack)])
            ) {
            Ok(())
        } else {
            Err(Malformed::NotYet(
                "a redirection of the next damage to its source's controller other than from you, of spells of given types, this turn",
            ))
        };
    }
    // "The next time that creature would deal combat damage this turn, it deals double that
    // damage instead."
    if let crate::Rewrite::MultiplyNext { times, .. } = rewrite {
        return if *times > 1
            && matches!(duration, Duration::EndOfTurn)
            && matching.to.is_none()
            && matches!(matching.source, Filter::Any)
        {
            Ok(())
        } else {
            Err(Malformed::NotYet(
                "multiplying the next damage of a permanent other than to anything, this turn",
            ))
        };
    }
    Ok(())
}

/// Combat damage multiplied, that anything deals to the permanents of a kind. The effect outlasts its
/// controller's leaving the game, so the filter of those permanents must not say "you".
const fn multiplied_among_permanents(
    matching: &crate::DamageMatch,
    rewrite: &crate::Rewrite,
) -> Checked {
    let of_a_kind = match &matching.to {
        Some(Recipients::Permanents(Objects::All {
            zone: Zone::Battlefield,
            filter,
        })) => about_the_object(filter, false),
        _ => false,
    };
    if of_a_kind
        && matches!(matching.combat, Some(true))
        && about_the_object(&matching.source, false)
        && matches!(rewrite, crate::Rewrite::Multiply(2..))
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "a lasting change of damage to permanents alone other than multiplying the combat damage to those of a kind",
        ))
    }
}

/// Whether `matching` is damage to you and the permanents of a kind.
const fn to_you_and_yours(matching: &crate::DamageMatch) -> bool {
    match &matching.to {
        Some(Recipients::Both(
            Players::You,
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
        )) => about_the_object(filter, true),
        _ => false,
    }
}

/// Whether `matching` is damage to the permanents of a kind that asks only what they are and
/// whether you control them, which the damage rules read as the damage would be dealt.
const fn to_permanents_of_a_kind(matching: &crate::DamageMatch) -> bool {
    match &matching.to {
        Some(Recipients::Permanents(Objects::All {
            zone: Zone::Battlefield,
            filter,
        })) => about_the_object(filter, true),
        _ => false,
    }
}
