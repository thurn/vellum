//! How a game ended, and the abilities that name its cause.

use super::{AbilityClass, AbilityRef, Culprit, LossReason, Moment, OutcomeView, name, side};
use vellum_engine::card::{Ability, AbilityKind, Face, FaceAbility};
use vellum_engine::event::LossCause;
use vellum_engine::{GameTable, Layout, Observation, Outcome, Seat};

pub(super) fn outcome_view<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    over: Moment<'_, L>,
) -> OutcomeView {
    let Moment::Over {
        outcome,
        cause,
        hurt_by,
    } = over
    else {
        unreachable!("the game is over");
    };
    match outcome {
        Outcome::Win(player) => {
            // The last to lose: in a game of more than two, the others left before it ended.
            let loser = obs.player(last_loser(obs, player));
            let (reason, by) = match cause {
                Some(LossCause::Life) => (
                    LossReason::Life,
                    hurt_by
                        .and_then(|r| name(t, obs, r.slot))
                        .map(|name| Culprit {
                            name: name.to_owned(),
                            ability: None,
                            text: None,
                        }),
                ),
                Some(LossCause::Library) => (LossReason::Library, None),
                Some(LossCause::Poison) => (LossReason::Poison, None),
                Some(LossCause::CommanderDamage) => (LossReason::CommanderDamage, None),
                Some(LossCause::Effect {
                    card,
                    face,
                    ability,
                    ..
                }) => (
                    LossReason::Effect,
                    Some(Culprit {
                        name: t.def(card).face_name(face).to_owned(),
                        ability: ability.map(|a| ability_ref(t.def(card).face(face), a)),
                        text: ability.and_then(|a| super::rules_text::unprinted(t, card, face, a)),
                    }),
                ),
                Some(LossCause::Concede) => (LossReason::Concede, None),
                // Without the loss's event, the state-based losses are read off the loser,
                // life first as the engine names them.
                None if loser.life() <= <L::Life as vellum_engine::Number>::ZERO => {
                    (LossReason::Life, None)
                }
                None if loser.drew_from_empty() => (LossReason::Library, None),
                None => (LossReason::Effect, None),
            };
            let teammates = obs.shown().team(player).without(player);
            let mut with: Vec<_> = (teammates.in_seat_order())
                .map(|teammate| side(obs, teammate))
                .collect();
            with.sort_unstable_by_key(|teammate| teammate.index());
            OutcomeView::Win {
                winner: side(obs, player),
                reason,
                by,
                with,
            }
        }
        Outcome::Draw => OutcomeView::Draw,
        Outcome::Stalled(reason) => OutcomeView::Stalled {
            reason: reason.into(),
        },
    }
}

/// The player who lost last in a game `winner` won: a player off the winning team who was still
/// in the game as it ended. The state keeps everyone who lost in its last round of losses among
/// its players, as nobody leaves a game that ends (see
/// [CR 104.2a](https://yawgatog.com/resources/magic-rules/#R1042a)): "A player still in the
/// game wins the game if that player's opponents have all left the game."
///
/// Of several, such as a team that lost together, the one the loss happened to as far as the
/// state shows it (no life left, a draw from an empty library), else the leader the others lose
/// with ([CR 104.3i](https://yawgatog.com/resources/magic-rules/#R1043i)), and otherwise the
/// first in turn order after the winner.
pub fn last_loser<L: Layout>(obs: Observation<'_, L>, winner: Seat) -> Seat {
    let s = obs.shown();
    let team = s.team(winner);
    let mut losers = s.players().without_all(team);
    if losers.is_empty() {
        losers = s.seated().without_all(team);
    }
    let in_turn = || s.players_in_turn_order_from(winner, losers);
    in_turn()
        .find(|&p| {
            let player = obs.player(p);
            player.life() <= <L::Life as vellum_engine::Number>::ZERO || player.drew_from_empty()
        })
        .or_else(|| in_turn().find(|&p| s.leaders().contains(p)))
        .or_else(|| in_turn().next())
        .expect("a game someone won seated someone else")
}

/// Why a player lost, as the protocol names it.
pub fn loss_reason<L: Layout>(cause: &LossCause<L>) -> LossReason {
    match cause {
        LossCause::Life => LossReason::Life,
        LossCause::Library => LossReason::Library,
        LossCause::Poison => LossReason::Poison,
        LossCause::Effect { .. } => LossReason::Effect,
        LossCause::Concede => LossReason::Concede,
        LossCause::CommanderDamage => LossReason::CommanderDamage,
    }
}

/// Where the rules text of `face` says ability `a`: the how-manyth of its kind.
pub(super) fn ability_ref(face: &Face, a: FaceAbility) -> AbilityRef {
    let (list, index) = match a {
        FaceAbility::Own(i) => (face.abilities, i.index()),
        FaceAbility::Grant(i) => (face.grants, i.index()),
    };
    let class = |a: &Ability| match a.kind() {
        AbilityKind::Triggered | AbilityKind::ManaChange => Some(AbilityClass::Triggered),
        AbilityKind::Activated | AbilityKind::Mana => Some(AbilityClass::Activated),
        AbilityKind::Static | AbilityKind::Replacement => Some(AbilityClass::Static),
        AbilityKind::Spell => None,
    };
    let kind = list
        .get(index)
        .and_then(class)
        .unwrap_or(AbilityClass::Static);
    AbilityRef {
        kind,
        nth: super::build::paragraphs_before(list, index, |a| class(a) == Some(kind)),
    }
}
