//! The question whether to prevent some of the damage a source would deal to a player
//! ([`Purpose::MayPrevent`](vellum_engine::card::Purpose::MayPrevent)), and whether to be dealt the
//! damage of a creature instead
//! ([`Purpose::MayTakeDamage`](vellum_engine::card::Purpose::MayTakeDamage)), and how much of some
//! damage a shield or a redirection applies to
//! ([`Purpose::DamageShare`](vellum_engine::card::Purpose::DamageShare)).

use vellum_engine::card::DamageSharePart;
use vellum_engine::{Decision, GameTable, Layout, Observation};
use vellum_messages::Msg;

use super::PromptView;
use crate::protocol::{Side, side};

/// "Prevent 3 damage to you?", with the source of the damage below it while that is still there, or
/// [`take`] for the question about the damage of a creature.
pub(super) fn word<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    if d.prompt.purpose == vellum_engine::card::Purpose::MayTakeDamage {
        return take(view, t, obs, d);
    }
    let Some(player) = d.prompt.prevents_damage_to() else {
        return;
    };
    let count = i64::from(d.prompt.count);
    view.title = match side(obs, player) {
        Side::YOU => Msg::prompt_may_prevent_you(count),
        _ if obs.shown().seated().count() == 2 => Msg::prompt_may_prevent_opponent(count),
        other => {
            let seat = i64::try_from(other.index()).unwrap_or(i64::MAX);
            Msg::prompt_may_prevent_player(count, Msg::hud_shortcut_seat(seat))
        }
    };
    if let Some(source) = d
        .about
        .one_per_stack()
        .sole()
        .and_then(|slot| obs.copiable(slot))
    {
        view.subtitle = Msg::prompt_may_prevent_source(source.name(t));
    }
}

/// "Take 3 damage?", with the creature that would be dealt it below.
fn take<L: Layout>(view: &mut PromptView, t: &GameTable, obs: Observation<'_, L>, d: &Decision<L>) {
    view.title = Msg::prompt_may_take_damage_title(i64::from(d.prompt.count));
    if let Some(creature) = d
        .about
        .one_per_stack()
        .sole()
        .and_then(|slot| obs.copiable(slot))
    {
        view.subtitle = Msg::prompt_may_take_damage_instead(creature.name(t));
    }
}

/// "Prevent how much of the 2 damage from Grizzly Bears?", or of the damage to a permanent or a
/// player, and "Redirect" for an effect that deals it to something else.
pub(super) fn share<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    let Some((part, redirects)) = d.prompt.damage_share_of() else {
        return;
    };
    let count = i64::from(d.prompt.count);
    let name = || {
        (d.about
            .one_per_stack()
            .sole()
            .and_then(|slot| obs.copiable(slot)))
        .map(|object| object.name(t))
    };
    view.title = match (part, redirects) {
        (DamageSharePart::From, false) if let Some(source) = name() => {
            Msg::prompt_damage_share_from(count, source)
        }
        (DamageSharePart::From, true) if let Some(source) = name() => {
            Msg::prompt_redirect_share_from(count, source)
        }
        (DamageSharePart::To, false) if let Some(permanent) = name() => {
            Msg::prompt_damage_share_to(count, permanent)
        }
        (DamageSharePart::To, true) if let Some(permanent) = name() => {
            Msg::prompt_redirect_share_to(count, permanent)
        }
        (DamageSharePart::ToPlayer(player), _) => match (side(obs, player), redirects) {
            (Side::YOU, false) => Msg::prompt_damage_share_you(count),
            (Side::YOU, true) => Msg::prompt_redirect_share_you(count),
            (other, _) => {
                let seat = Msg::hud_shortcut_seat(i64::try_from(other.index()).unwrap_or(i64::MAX));
                if redirects {
                    Msg::prompt_redirect_share_to(count, seat)
                } else {
                    Msg::prompt_damage_share_to(count, seat)
                }
            }
        },
        (_, false) => Msg::prompt_damage_share_unnamed(count),
        (_, true) => Msg::prompt_redirect_share_unnamed(count),
    };
}
