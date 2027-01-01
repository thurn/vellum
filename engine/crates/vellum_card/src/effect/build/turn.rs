//! Builders for instructions that change the turn or end the game.

use crate::{
    AbilityIx, ControlSpan, Effect, Filter, Objects, PlayerDesignation, Players, TurnEffect,
};

/// [`TurnEffect::ControlPlayer`]: "you control [player] during that player's next turn".
pub const fn control_player(player: Players) -> Effect {
    Effect::Turn(TurnEffect::ControlPlayer(player, ControlSpan::NextTurn))
}

/// [`TurnEffect::ControlPlayer`]: "you gain control of [player] during that player's next turn. After
/// that turn, that player takes an extra turn".
pub const fn control_player_then_extra_turn(player: Players) -> Effect {
    Effect::Turn(TurnEffect::ControlPlayer(
        player,
        ControlSpan::NextTurnThenExtra,
    ))
}

/// [`TurnEffect::ControlPlayer`]: "you control [player] during their next combat phase".
pub const fn control_player_in_combat(player: Players) -> Effect {
    Effect::Turn(TurnEffect::ControlPlayer(
        player,
        ControlSpan::NextCombatPhase,
    ))
}

/// [`TurnEffect::ControlPlayer`]: "you control [player] until this finishes resolving". What the
/// instruction before acted on stays "that card" for the one after.
pub const fn control_player_until_resolved(player: Players) -> Effect {
    Effect::Turn(TurnEffect::ControlPlayer(
        player,
        ControlSpan::ThisResolution,
    ))
}

/// [`TurnEffect::ControlPlayer`]: "if [the card that the instruction before played] is cast as a spell,
/// you control [player] while that spell is resolving".
pub const fn control_player_as_it_resolves(player: Players) -> Effect {
    Effect::Turn(TurnEffect::ControlPlayer(
        player,
        ControlSpan::ThatSpellResolving,
    ))
}

/// [`TurnEffect::ControlPlayerBy`]: "[controller] controls [player] during [player]'s next turn".
pub const fn controls_next_turn(controller: Players, player: Players) -> Effect {
    Effect::Turn(TurnEffect::ControlPlayerBy {
        controller,
        player,
        span: ControlSpan::NextTurn,
    })
}

/// [`TurnEffect::ExtraTurn`]: "[player] takes an extra turn after this one".
pub const fn extra_turn(player: Players) -> Effect {
    Effect::Turn(TurnEffect::ExtraTurn(player, None))
}

/// An extra turn with a delayed ability tied to that turn. Use a trigger made with
/// [`crate::Trigger::during_extra_turn`] at index `ability` on this face, counting from zero.
pub const fn extra_turn_with_trigger(player: Players, ability: u8) -> Effect {
    Effect::Turn(TurnEffect::ExtraTurn(player, Some(AbilityIx::new(ability))))
}

/// [`crate::KeywordEffect::ExtraTurn`]: "[player] takes an extra turn after this one. During that
/// turn, [rule change]." A delayed ability of that turn is named as [`extra_turn_with_trigger`]
/// names it.
pub const fn extra_turn_with_rule(extra: &'static crate::KeywordEffect) -> Effect {
    Effect::Keyword(extra)
}

/// [`TurnEffect::EndTurn`]: "End the turn".
pub const fn end_turn() -> Effect {
    Effect::Turn(TurnEffect::EndTurn)
}

/// [`TurnEffect::ReverseTurnOrder`]: "Reverse the game's turn order." ([CR 103.1]): "The game's default
/// turn order begins with the starting player and proceeds clockwise." From then on the turn order
/// runs the other way around the table, and so does everything that follows it: who takes the next
/// turn that is not an extra turn, who receives priority next and in which order players choose (see
/// CR 101.4). Nobody changes seats, so "the player to your right" is the same player. A second
/// reversal restores the default order, and in a game of two players it changes nothing. Aeon
/// Engine.
///
/// [CR 103.1]: https://yawgatog.com/resources/magic-rules/#R1031
pub const fn reverse_turn_order() -> Effect {
    Effect::Turn(TurnEffect::ReverseTurnOrder)
}

/// [`TurnEffect::RestartGame`]: restart the game, keeping the linked exiled cards matching
/// `filter` for the ability's controller to put onto the battlefield after mulligans.
pub const fn restart_game(filter: Filter) -> Effect {
    Effect::Turn(TurnEffect::RestartGame { filter })
}

/// [`TurnEffect::WinGame`]: "[player] wins the game".
pub const fn win_game(player: Players) -> Effect {
    Effect::Turn(TurnEffect::WinGame(player))
}

/// [`TurnEffect::DrawGame`]: "The game is a draw."
pub const fn draw_game() -> Effect {
    Effect::Turn(TurnEffect::DrawGame)
}

/// [`TurnEffect::LoseGame`]: "[player] loses the game".
pub const fn lose_game(player: Players) -> Effect {
    Effect::Turn(TurnEffect::LoseGame(player))
}

/// [`Effect::TakeDesignation`] of the monarch: "[player] becomes the monarch".
pub const fn become_monarch(player: Players) -> Effect {
    Effect::TakeDesignation {
        player,
        designation: PlayerDesignation::Monarch,
    }
}

/// [`Effect::TakeDesignation`] of the initiative: "[player] takes the initiative".
pub const fn take_initiative(player: Players) -> Effect {
    Effect::TakeDesignation {
        player,
        designation: PlayerDesignation::Initiative,
    }
}

/// [`Effect::Venture`]: "[player] ventures into the dungeon".
pub const fn venture(player: Players) -> Effect {
    Effect::Venture { player }
}

/// [`Effect::RingTempts`]: "the Ring tempts [players]". A card that says it lists the Ring's
/// emblems among what it creates ([`crate::designations::RING_LEVELS`]), as Boromir, Warden of
/// the Tower and Call of the Ring do.
pub const fn ring_tempts(players: Players) -> Effect {
    Effect::RingTempts(players)
}

/// [`Effect::VentureIntoUndercity`]: "[player] ventures into Undercity".
pub const fn venture_into_undercity(player: Players) -> Effect {
    Effect::VentureIntoUndercity { player }
}

/// [`Effect::SkipNextUntap`]: "[objects] don't untap during their controller's next untap
/// step" (see CR 502.3): a mark on each, read and cleared in the untap step of whoever controls
/// it then. Sleep.
pub const fn skip_next_untap(objects: Objects) -> Effect {
    Effect::SkipNextUntap(objects)
}
