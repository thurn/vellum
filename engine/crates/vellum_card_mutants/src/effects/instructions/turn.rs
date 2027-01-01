//! Neighbouring values of instructions that change the turn.

use vellum_card::effect::ExtraTurn;
use vellum_card::{AbilityIx, ControlSpan, Effect, KeywordEffect, Players, TimeOfDay, TurnEffect};

use super::{Kind, leak, players};

pub(super) fn extra_turn(
    player: Players,
    ability: Option<AbilityIx>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, player) in players(player) {
        add(
            Kind::EffectPlayers,
            name,
            Effect::Turn(TurnEffect::ExtraTurn(player, ability)),
        );
    }
    if ability.is_some() {
        add(
            Kind::SequenceStep,
            "omit the turn's delayed trigger".to_owned(),
            Effect::Turn(TurnEffect::ExtraTurn(player, None)),
        );
    }
}

/// Another player's extra turn, one with no delayed trigger, and one that changes no rule.
pub(super) fn extra_turn_with_rule(extra: ExtraTurn, add: &mut impl FnMut(Kind, String, Effect)) {
    let with = |extra| Effect::Keyword(leak(KeywordEffect::ExtraTurn(extra)));
    for (name, player) in players(extra.player) {
        add(
            Kind::EffectPlayers,
            name,
            with(ExtraTurn { player, ..extra }),
        );
    }
    if extra.delayed.is_some() {
        let delayed = None;
        add(
            Kind::SequenceStep,
            "omit the turn's delayed trigger".to_owned(),
            with(ExtraTurn { delayed, ..extra }),
        );
    }
    add(
        Kind::SequenceStep,
        "omit the turn's rule change".to_owned(),
        Effect::Turn(TurnEffect::ExtraTurn(extra.player, extra.delayed)),
    );
}

/// Another player controlled, or the same player during another span. The neighbour of a control
/// that gives an extra turn is the same control without it.
pub(super) fn control_player(
    player: Players,
    span: ControlSpan,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, player) in super::recipients(player) {
        add(
            Kind::EffectPlayers,
            name,
            Effect::Turn(TurnEffect::ControlPlayer(player, span)),
        );
    }
    let other = match span {
        ControlSpan::NextTurn => ControlSpan::NextCombatPhase,
        ControlSpan::NextCombatPhase
        | ControlSpan::NextTurnThenExtra
        | ControlSpan::WhileSearching
        | ControlSpan::ThatSpellResolving => ControlSpan::NextTurn,
        ControlSpan::ThisResolution => ControlSpan::ThatSpellResolving,
    };
    add(
        Kind::ModifyDuration,
        format!("{other:?}"),
        Effect::Turn(TurnEffect::ControlPlayer(player, other)),
    );
}

/// The control the other way round, and by the effect's controller instead of the one named.
pub(super) fn control_player_by(
    controller: Players,
    player: Players,
    span: ControlSpan,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::EffectPlayers,
        "controller and controlled swapped".to_owned(),
        Effect::Turn(TurnEffect::ControlPlayerBy {
            controller: player,
            player: controller,
            span,
        }),
    );
    add(
        Kind::EffectPlayers,
        "you control them".to_owned(),
        Effect::Turn(TurnEffect::ControlPlayer(player, span)),
    );
}

/// The name of the neighbour that omits an instruction which only changes the course of the
/// game or turn: adding a step, restarting the game or ending the turn.
pub(super) fn omission(effect: &Effect) -> String {
    match effect {
        Effect::Turn(TurnEffect::AdditionalStep(_)) => "omit adding the step",
        Effect::Turn(TurnEffect::RestartGame { .. }) => "omit restarting the game",
        _ => "omit ending the turn",
    }
    .to_owned()
}

/// Ventures can be instructed for different players with the same dungeon restriction.
pub(super) fn venture(player: Players, effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    for (name, player) in players(player) {
        let changed = if matches!(effect, Effect::VentureIntoUndercity { .. }) {
            Effect::VentureIntoUndercity { player }
        } else {
            Effect::Venture { player }
        };
        add(Kind::EffectPlayers, name, changed);
    }
}

/// "It becomes day" becomes "it becomes night", and the other way around.
pub(super) fn other_time(time: TimeOfDay, add: &mut impl FnMut(Kind, String, Effect)) {
    let other = match time {
        TimeOfDay::Night => TimeOfDay::Day,
        TimeOfDay::Day | TimeOfDay::Neither => TimeOfDay::Night,
    };
    add(
        Kind::EffectCondition,
        "other time of day".into(),
        Effect::ItBecomes(other),
    );
}
