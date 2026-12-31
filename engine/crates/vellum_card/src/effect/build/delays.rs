//! Builders for delayed triggered abilities: when they trigger, and what they carry.

use crate::effect::{Amount, Effect, Objects, Players};
use crate::index::AbilityIx;

/// [`Effect::Delay`] carrying nothing: "[when], [effect]", the delayed triggered ability
/// that is the `ability`th of its face, counting from 0.
///
/// "[When], [effect]", said in the middle of an effect: creates a delayed triggered ability
/// ([CR 603.7a](https://yawgatog.com/resources/magic-rules/#R6037a)): "Delayed triggered
/// abilities are created during the resolution of spells or abilities". Its controller
/// is the player who controls what is resolving
/// ([CR 603.7d](https://yawgatog.com/resources/magic-rules/#R6037d),
/// [CR 603.7e](https://yawgatog.com/resources/magic-rules/#R6037e)), and its source is
/// that spell or that ability's source.
///
/// The ability is one of its face's, written with a delayed trigger ([`crate::Trigger::next`])
/// and named here by its place among them: a game keeps a waiting ability as its card, face and
/// place. `carrying` is a number (none carries 0) settled as this instruction is reached
/// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)), which the delayed ability
/// reads when it resolves, as "add an amount of {C} equal to that spell's mana value".
/// `object`, settled the same way, is the one object the delayed ability names as
/// [`Objects::Carried`]: the objects the expression names, as they are then.
pub const fn delay(ability: u8) -> Effect {
    Effect::Delay {
        ability: AbilityIx::new(ability),
        carrying: None,
        object: None,
        player: None,
    }
}

/// [`Effect::Delay`] carrying a number: "[when], [effect]", the delayed triggered ability
/// that is the `ability`th of its face, counting from 0, which reads `carrying` as
/// [`carried`](super::carried).
pub const fn delay_carrying(ability: u8, carrying: Amount) -> Effect {
    Effect::Delay {
        ability: AbilityIx::new(ability),
        carrying: Some(carrying),
        object: None,
        player: None,
    }
}

/// [`Effect::Delay`] carrying one or more objects: "[when], [effect]", the delayed triggered ability
/// that is the `ability`th of its face, which reads `object` as [`carried_object`](super::carried_object).
/// `Objects::And(&target(), &Objects::Paid(CostAction::Sacrifice))` is "that card and the
/// sacrificed card": the card the cost sacrificed is carried from the zone it went to.
/// [`permanents`](super::permanents) carries the permanents the filter names as this instruction
/// runs: "those creatures", for which no instruction before need have acted on them.
pub const fn delay_with(ability: u8, object: Objects) -> Effect {
    Effect::Delay {
        ability: AbilityIx::new(ability),
        carrying: None,
        object: Some(object),
        player: None,
    }
}

/// [`Effect::Delay`] carrying a number and one or more objects: "return it ... with one fewer
/// revival counter on it at the beginning of the next end step". The delayed triggered ability,
/// the `ability`th of its face, reads `carrying` as [`carried`](super::carried) and `object` as
/// [`carried_object`](super::carried_object).
pub const fn delay_carrying_with(ability: u8, carrying: Amount, object: Objects) -> Effect {
    Effect::Delay {
        ability: AbilityIx::new(ability),
        carrying: Some(carrying),
        object: Some(object),
        player: None,
    }
}

/// [`Effect::Delay`] carrying the card the ability triggered on and `player`, both settled as this
/// instruction is reached (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)), as in
/// "choose target opponent. That player puts this card from its owner's graveyard onto the
/// battlefield under their control at the beginning of the next end step". The delayed triggered
/// ability, the `ability`th of its face, waits for a step of any player's turn. It names the card
/// as [`carried_object`](super::carried_object) and the player as [`Players::ThatPlayer`]. `card`
/// is [`Objects::TriggeredOnIn`]: with that card gone, or no such player, nothing is created.
/// Endless Whispers.
pub const fn delay_with_player(ability: u8, card: Objects, player: Players) -> Effect {
    Effect::Delay {
        ability: AbilityIx::new(ability),
        carrying: None,
        object: Some(card),
        player: Some(player),
    }
}

/// [`Effect::Delay`] carrying what the instruction before acted on ([`Objects::Those`]) and
/// `player`, both settled as this instruction is reached (see [CR 608.2h]), for a step of the next
/// turn that `player` takes: "At the beginning of that turn's end step, destroy each of the chosen
/// creatures that didn't attack this turn". The delayed triggered ability, the `ability`th of its
/// face, is written with [`crate::Trigger::during_their_next_turn`] and names the objects as
/// [`carried_object`](super::carried_object). With none of those objects, nothing is created.
/// Oracle en-Vec.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const fn delay_in_their_next_turn(ability: u8, player: Players) -> Effect {
    Effect::Delay {
        ability: AbilityIx::new(ability),
        carrying: None,
        object: Some(Objects::Those),
        player: Some(player),
    }
}

/// [`Effect::Delay`] carrying `player`, settled as this instruction is reached (see [CR 608.2h]),
/// as in "Its controller may draw up to two cards at the beginning of the next turn's upkeep". The
/// delayed triggered ability, the `ability`th of its face, names that player as
/// [`Players::ThatPlayer`]. Arcane Denial.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const fn delay_for_player(ability: u8, player: Players) -> Effect {
    Effect::Delay {
        ability: AbilityIx::new(ability),
        carrying: None,
        object: None,
        player: Some(player),
    }
}

/// [`Effect::GrantTrigger`]: "until [duration], whenever [event], [effect]", the delayed
/// triggered ability with a stated duration ([`crate::Trigger::until`]) that is the
/// `ability`th of its face, counting from 0, as Jace, Architect of Thought's +1 is. It triggers
/// every time its event happens until that duration ends (see CR 603.7b), unless it is
/// [`delay_about`]'s, which has none. Its controller and source are an [`Effect::Delay`]'s.
pub const fn grant_trigger(ability: u8) -> Effect {
    Effect::GrantTrigger {
        ability: AbilityIx::new(ability),
        player: None,
    }
}

/// [`grant_trigger`] of an ability about `player`, fixed as the instruction resolves: "Choose
/// target opponent. Whenever a creature you control deals combat damage to that player this
/// turn, create a tapped Treasure token." (Great Train Heist). The trigger is on damage dealt to
/// a player ([`crate::DealtTo::Player`]), on each spell that player casts until the end of the turn or
/// of their next turn ([`crate::Duration::EndOfTheirNextTurn`]), or on that player's next step or
/// spell ([`delay_about`]), and its [`crate::Trigger::whose`] is [`Players::ThatPlayer`]. If the player was a target that has become illegal, nothing is
/// granted ([CR 608.2b]): "Illegal targets, if any, won't be affected by parts of a resolving
/// spell's effect for which they're illegal."
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
pub const fn grant_trigger_about(ability: u8, player: Players) -> Effect {
    Effect::GrantTrigger {
        ability: AbilityIx::new(ability),
        player: Some(player),
    }
}

/// "At the beginning of that player's next [step], [effect]": the delayed triggered ability that
/// is the `ability`th of its face, about `player`, fixed as the instruction resolves. Its trigger
/// is `Trigger::step(step, Players::ThatPlayer).next()`, so it triggers once ([CR 603.7b]), in the
/// next such step of that player's turns, and its effect names them as [`Players::ThatPlayer`].
/// Faramir, Prince of Ithilien.
///
/// Also "when that player next casts a spell, [effect]", whose trigger is
/// `Trigger::casts(Players::ThatPlayer, filter).next()`. With several players the instruction makes
/// an ability for each, and each triggers once. So made before the first turn of
/// [`Players::EachOpponent`], it is "when each opponent casts their first spell of the game".
/// Chancellor of the Annex.
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
pub const fn delay_about(ability: u8, player: Players) -> Effect {
    grant_trigger_about(ability, player)
}
