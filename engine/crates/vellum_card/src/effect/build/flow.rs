//! Builders for the order of instructions and the choices between them: sequences,
//! "if", "may", "unless", choosing objects, and delayed abilities.

use crate::continuous::ChosenKind;
use crate::cost::Cost;
use crate::effect::{
    Amount, ChoiceEffect, Condition, Effect, KeywordEffect, LeftRight, Objects, PickLimit, Players,
    Stop,
};
use crate::filter::{Filter, Stat};
use crate::index::AbilityIx;
use crate::mana::ManaCost;
use crate::prompt::Prompt;

/// [`Effect::Sequence`]: each instruction in turn.
pub const fn sequence(effects: &'static [Effect]) -> Effect {
    Effect::Sequence(effects)
}

/// [`Effect::If`] with nothing otherwise: "if [condition], [then]".
pub const fn if_then(condition: Condition, then: &'static Effect) -> Effect {
    Effect::If {
        condition,
        then,
        otherwise: None,
    }
}

/// [`Effect::If`]: "if [condition], [then]. Otherwise, [otherwise]."
pub const fn if_else(
    condition: Condition,
    then: &'static Effect,
    otherwise: &'static Effect,
) -> Effect {
    Effect::If {
        condition,
        then,
        otherwise: Some(otherwise),
    }
}

/// [`Effect::May`]: "[player] may [effect]".
pub const fn may(player: Players, effect: &'static Effect) -> Effect {
    Effect::May { player, effect }
}

/// [`Effect::Unless`] of mana: "[effect] unless [player] pays [cost]".
pub const fn unless_pays(effect: &'static Effect, player: Players, cost: ManaCost) -> Effect {
    unless(effect, player, Cost::mana(cost))
}

/// [`Effect::EachMayPay`]: "Each [player] may [pay `cost`]. Then [effect]", where the last
/// instruction is about "each [player] who didn't" ([`Players::Unpaid`]). Each player in turn order
/// chooses what they give, or nothing, and then all of it is given at once ([CR 101.4]): "Then the
/// actions happen simultaneously." The last instruction follows once for all who did not
/// ([CR 118.12a]): "[A player may do something else]. If [that player doesn't], [do something]."
/// `cost` is a sacrifice, a discard or [`crate::CostPart::OneOf`] of those, and a player with
/// nothing to give has not paid.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
pub const fn each_may_pay(players: Players, cost: Cost, then_unpaid: &'static Effect) -> Effect {
    Effect::EachMayPay {
        players,
        cost,
        then_unpaid,
    }
}

/// [`Effect::Unless`]: "[effect] unless [player] [pays a cost]".
pub const fn unless(effect: &'static Effect, player: Players, cost: Cost) -> Effect {
    Effect::Unless {
        effect,
        player,
        cost,
    }
}

/// [`Effect::UnlessAny`]: "[effect] unless any [player of `players`] [pays a cost]". Each of
/// them is asked in turn order until one pays (see [CR 118.12a]).
///
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
pub const fn unless_any(effect: &'static Effect, players: Players, cost: Cost) -> Effect {
    Effect::UnlessAny {
        effect,
        players,
        cost,
    }
}

/// [`Effect::Repeat`] that [`Stop::PlayerChooses`]: "[body]. [Player] may repeat this
/// process any number of times."
pub const fn may_repeat(player: Players, body: &'static Effect) -> Effect {
    Effect::Repeat {
        player,
        body,
        stop: Stop::PlayerChooses,
    }
}

/// [`Effect::Repeat`] that stops [`Stop::Unless`] `condition` holds after a pass: "[body]. If
/// [condition], repeat this process."
pub const fn repeat_while(
    player: Players,
    body: &'static Effect,
    condition: &'static Condition,
) -> Effect {
    Effect::Repeat {
        player,
        body,
        stop: Stop::Unless(condition),
    }
}

/// [`Effect::Repeat`] for [`Stop::Times`]: "[body] [times] times", one pass after another. The
/// outcome, [`Objects::Those`](crate::Objects::Those), is what all of them acted on.
pub const fn do_times(times: &'static Amount, body: &'static Effect) -> Effect {
    Effect::Repeat {
        player: Players::You,
        body,
        stop: Stop::Times(times),
    }
}

/// "[Body]. If [condition], [then] and repeat this process."
pub const fn repeat_while_then(
    player: Players,
    body: &'static Effect,
    condition: &'static Condition,
    then: &'static Effect,
) -> Effect {
    Effect::Repeat {
        player,
        body,
        stop: Stop::UnlessThen { condition, then },
    }
}

/// [`Effect::ForEachPlayer`]: `effect` for each of `players`, who is [`that_player`](super::that_player) in it.
pub const fn for_each_player(players: Players, effect: &'static Effect) -> Effect {
    Effect::ForEachPlayer {
        players,
        starting_with_you: false,
        effect,
    }
}

/// [`Effect::ForEachPlayer`] in turn order from the ability's controller: "starting with you,
/// each player [effect]".
pub const fn starting_with_you(players: Players, effect: &'static Effect) -> Effect {
    Effect::ForEachPlayer {
        players,
        starting_with_you: true,
        effect,
    }
}

/// [`Effect::ForEachTarget`]: `effect` for each target of the `spec`th "target", which alone
/// that word names in it.
pub const fn for_each_target(spec: u8, effect: &'static Effect) -> Effect {
    Effect::ForEachTarget {
        spec: crate::SpecIx::new(spec),
        effect,
    }
}

/// [`Effect::ForEachObject`]: `effect` for each of `objects`, which is [`Objects::Each`] in it.
pub const fn for_each_object(objects: Objects, effect: &'static Effect) -> Effect {
    Effect::ForEachObject { objects, effect }
}

/// [`Effect::ForEachColor`]: "for each color, put a +1/+1 counter on a Dragon you control of
/// that color", as Call the Spirit Dragons says. `body` is a sequence of an
/// [`Effect::Choose`] with [`crate::Purpose::ChooseOfColor`] and an [`Effect::AddCounters`] on
/// [`Objects::Those`]. The choice is made once for each of the five colors, white, blue, black,
/// red and green in that order, and [`Filter::Chosen`] of a color reads the one it is being
/// made for. Then all the counters are put at the same time, so an object chosen for two
/// colors gets both of its counters at once. To the instructions after, [`Objects::Those`] is
/// each object that got a counter, once however many it got.
pub const fn for_each_color(body: &'static Effect) -> Effect {
    Effect::ForEachColor(body)
}

/// [`Effect::OneOf`]: "[do this] or [do that]", as Ghostly Dancers says. It is no modal
/// ability, whose mode is chosen as it is put on the stack: the controller chooses as the
/// instruction is reached ([CR 608.2d]): "If an effect of a spell or ability offers any choices
/// other than choices already made as part of casting the spell, activating the ability, or
/// otherwise putting the spell or ability on the stack, the player announces these while
/// applying the effect. The player can’t choose an option that’s illegal or impossible". Only
/// the possible ones are offered, and with one of them there is no question.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub const fn one_of(effects: &'static [Effect]) -> Effect {
    Effect::OneOf(effects)
}

/// [`ChoiceEffect::OneOfBy`](crate::ChoiceEffect::OneOfBy): [`one_of`] these, as `player` chooses.
pub const fn one_of_by(player: Players, effects: &'static [Effect]) -> Effect {
    Effect::Choice(crate::ChoiceEffect::OneOfBy {
        player,
        effects,
        villainous: false,
    })
}

/// [`ChoiceEffect::OneOfBy`](crate::ChoiceEffect::OneOfBy), villainous: "[`player`] faces a
/// villainous choice — [one], or [other]" ([CR 701.55a]). The two instructions name the player who
/// chooses as `player` does, and the player may choose one that can't be done. Damocles Base,
/// Sword of Kang.
///
/// [CR 701.55a]: https://yawgatog.com/resources/magic-rules/#R70155a
pub const fn villainous_choice(player: Players, options: &'static [Effect; 2]) -> Effect {
    Effect::Choice(crate::ChoiceEffect::OneOfBy {
        player,
        effects: options,
        villainous: true,
    })
}

/// [`Effect::Choose`]: "[player] chooses one of [among]", for what `prompt` says.
pub const fn choose(player: Players, among: Objects, prompt: Prompt) -> Effect {
    Effect::Choose {
        player,
        among,
        prompt,
        optional: false,
        hidden: false,
    }
}

/// [`Effect::Choose`], optional: "[player] may choose one of [among]", for what `prompt`
/// says.
pub const fn may_choose(player: Players, among: Objects, prompt: Prompt) -> Effect {
    Effect::Choose {
        player,
        among,
        prompt,
        optional: true,
        hidden: false,
    }
}

/// [`Effect::Choose`], mandatory and hidden: "[player] chooses one of [among]", without
/// revealing which until the effect goes on (CR 101.4a), for what `prompt` says.
pub const fn choose_hidden(player: Players, among: Objects, prompt: Prompt) -> Effect {
    Effect::Choose {
        player,
        among,
        prompt,
        optional: false,
        hidden: true,
    }
}

/// [`Effect::Choose`], optional and hidden: "[player] may choose one of [among]", without
/// revealing which until the effect goes on (CR 101.4a), for what `prompt` says.
pub const fn may_choose_hidden(player: Players, among: Objects, prompt: Prompt) -> Effect {
    Effect::Choose {
        player,
        among,
        prompt,
        optional: true,
        hidden: true,
    }
}

/// [`Effect::ChooseCards`]: "[player] searches [among] for [count] cards", exactly that many
/// or all there are, as Doomsday searches "your library and graveyard for five cards". The
/// cards chosen are [`Objects::Those`] to the next instruction.
pub const fn choose_cards(player: Players, among: Objects, count: u8) -> Effect {
    Effect::ChooseCards {
        player,
        among,
        count: Amount::Fixed(count),
        limit: PickLimit::Exactly,
        prompt: Prompt::new(crate::Purpose::Search),
    }
}

/// [`Effect::ChooseCards`] that is no search: "[player] chooses [count] cards from among
/// [among]", exactly that many or all there are, as Sylvan Library has you "choose two cards in
/// your hand drawn this turn" and Gifts Ungiven has "an opponent [choose] two of those cards".
/// The cards chosen are [`Objects::Those`] to the next instruction.
pub const fn choose_cards_among(player: Players, among: Objects, count: u8) -> Effect {
    Effect::ChooseCards {
        player,
        among,
        count: Amount::Fixed(count),
        limit: PickLimit::Exactly,
        prompt: Prompt::new(crate::Purpose::Choose),
    }
}

/// [`Effect::ChooseCards`]: "[player] chooses [count] cards from their hand", exactly that many
/// or all there are ("Select this many cards from that player's hand"). The player chooses
/// privately, and the cards are [`Objects::Those`] to the next instruction.
pub const fn choose_hand_count(player: &'static Players, count: Amount) -> Effect {
    Effect::ChooseCards {
        player: *player,
        among: super::hand_of(player),
        count,
        limit: PickLimit::Exactly,
        prompt: Prompt::new(crate::Purpose::Choose),
    }
}

/// [`Effect::ChooseCards`] of "any number of [among]", none included, which `prompt` says what
/// is done with: the choice of an instruction such as "you may sacrifice any number of other
/// creatures" ([CR 107.1c](https://yawgatog.com/resources/magic-rules/#R1071c)): "If a rule or
/// ability instructs a player to choose “any number,” that player may choose any positive number
/// or zero, unless something (such as damage or counters) is being divided or distributed among
/// “any number” of players and/or objects." The objects chosen are [`Objects::Those`] to the next
/// instruction, and how many they are its [`Amount::ThatMany`].
pub const fn choose_any_number(player: Players, among: Objects, prompt: Prompt) -> Effect {
    Effect::ChooseCards {
        player,
        among,
        count: Amount::Fixed(u8::MAX),
        limit: PickLimit::UpTo,
        prompt,
    }
}

/// [`Effect::ChooseCards`] of "up to [count] [among] with total [stat] [total] or less", none
/// included ([`PickLimit::UpToTotal`]): Lively Dirge's "up to two creature cards with total mana
/// value 4 or less from your graveyard", which targets none of them. The cards chosen are
/// [`Objects::Those`] to the next instruction.
pub const fn choose_up_to_total(
    player: Players,
    among: Objects,
    count: u8,
    (stat, total): (Stat, u8),
    prompt: Prompt,
) -> Effect {
    Effect::ChooseCards {
        player,
        among,
        count: Amount::Fixed(count),
        limit: PickLimit::UpToTotal(stat, total),
        prompt,
    }
}

/// [`Effect::ChooseCards`] of up to one card of `among` for each kind of its [`Filter::AnyOf`],
/// none included ([`PickLimit::OneOfEach`]): "a Saga card and/or a land card from among them".
/// The cards chosen are [`Objects::Those`] to the next instruction.
pub const fn choose_one_of_each(player: Players, among: Objects, prompt: Prompt) -> Effect {
    choose_each_kind(player, among, prompt, PickLimit::OneOfEach)
}

/// [`Effect::ChooseCards`] of one remaining card of `among` for each kind of its
/// [`Filter::AnyOf`], in order. A kind with no candidate is skipped. The cards chosen are
/// [`Objects::Those`] to the next instruction.
pub const fn choose_one_of_each_in_order(
    player: Players,
    among: Objects,
    prompt: Prompt,
) -> Effect {
    choose_each_kind(player, among, prompt, PickLimit::OneOfEachInOrder)
}

/// [`Effect::ChooseCards`] of a card of `among` for each kind of its [`Filter::AnyOf`], as
/// many as can be filled with no card for two ([`PickLimit::MostOfEach`]): "a creature card and
/// a land card". The cards chosen are [`Objects::Those`] to the next instruction.
pub const fn choose_most_of_each(player: Players, among: Objects, prompt: Prompt) -> Effect {
    choose_each_kind(player, among, prompt, PickLimit::MostOfEach)
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "the length is asserted to fit"
)]
const fn choose_each_kind(
    player: Players,
    among: Objects,
    prompt: Prompt,
    limit: PickLimit,
) -> Effect {
    let Objects::Matching(_, Filter::AnyOf(kinds)) = among else {
        panic!("one of each kind needs a set narrowed by a Filter::AnyOf");
    };
    assert!(
        kinds.len() < u8::MAX as usize,
        "more kinds than a count holds"
    );
    Effect::ChooseCards {
        player,
        among,
        count: Amount::Fixed(kinds.len() as u8),
        limit,
        prompt,
    }
}

/// [`Effect::ChooseCards`] of any number of `among` with different names, none included
/// ([`PickLimit::DifferentNames`]): "choose any number of artifact tokens and/or creature tokens
/// you control with different names". What is chosen is [`Objects::Those`] to the next instruction.
pub const fn choose_different_names(player: Players, among: Objects, prompt: Prompt) -> Effect {
    Effect::ChooseCards {
        player,
        among,
        count: Amount::Fixed(u8::MAX),
        limit: PickLimit::DifferentNames,
        prompt,
    }
}

/// [`Effect::ChooseCards`] of any number of `among` with pairwise distinct values of `quality`,
/// none included ([`PickLimit::Distinct`]): "return any number of cards with different mana values
/// from your graveyard to your hand". What is chosen is [`Objects::Those`] to the next instruction.
pub const fn choose_distinct(
    player: Players,
    among: Objects,
    quality: crate::Quality,
    prompt: Prompt,
) -> Effect {
    Effect::ChooseCards {
        player,
        among,
        count: Amount::Fixed(u8::MAX),
        limit: PickLimit::Distinct(quality),
        prompt,
    }
}

/// [`Effect::FirstWilling`]: offers an optional action to `players` in turn order (CR 101.4),
/// runs `accept` once with [`Players::ThatPlayer`] for the first who agrees, or `decline` once
/// if all decline.
pub const fn first_willing(
    players: Players,
    accept: &'static Effect,
    decline: &'static Effect,
) -> Effect {
    Effect::FirstWilling(players, accept, decline)
}

/// [`Effect::ChooseValue`]: "[player] chooses [a card name]", "choose a color", remembered
/// for the rest of the resolution.
pub const fn choose_value(player: Players, kind: ChosenKind) -> Effect {
    Effect::ChooseValue {
        player,
        kind,
        among: None,
    }
}

/// [`Effect::ChooseValue`] of a creature type among those `among` leaves, [`Filter::Not`] of one
/// creature type: "choose a creature type other than Wall".
pub const fn choose_creature_type_among(player: Players, among: &'static Filter) -> Effect {
    Effect::ChooseValue {
        player,
        kind: ChosenKind::CreatureType,
        among: Some(among),
    }
}

/// [`Effect::ChooseValue`] of a player among those `among` names, a [`Filter::Whose`]: "you choose
/// one of them", as Loxodon Peacekeeper says. With one such player nothing is asked.
pub const fn choose_player_among(player: Players, among: &'static Filter) -> Effect {
    Effect::ChooseValue {
        player,
        kind: ChosenKind::Player,
        among: Some(among),
    }
}

/// [`Effect::ChooseValue`] of a card name among the names of cards `among` accepts: "choose a
/// nonland card name", as Cabal Therapy and Meddling Mage say.
pub const fn choose_name_among(player: Players, among: &'static Filter) -> Effect {
    Effect::ChooseValue {
        player,
        kind: ChosenKind::CardName,
        among: Some(among),
    }
}

/// [`Effect::ChooseValue`] of a card type among those `among` accepts: "choose artifact or
/// enchantment". `among` is a filter of card types only (`Filter::Types`, or `Filter::Not` of
/// one).
pub const fn choose_type_among(player: Players, among: &'static Filter) -> Effect {
    Effect::ChooseValue {
        player,
        kind: ChosenKind::CardType,
        among: Some(among),
    }
}

/// [`ChoiceEffect::NoteUnnotedCreatureType`]: "note a creature type that hasn't been noted for
/// [this]", which the instructions after it read as "that type".
pub const fn note_unnoted_creature_type() -> Effect {
    Effect::Choice(ChoiceEffect::NoteUnnotedCreatureType)
}

/// [`ChoiceEffect::ChooseUnchosenCardCopy`]: "choose a card name that hasn't been chosen from among
/// [names]. Create a copy of the card with the chosen name. You may cast the copy."
pub const fn may_cast_copy_of_unchosen(names: &'static [&'static str]) -> Effect {
    Effect::Choice(ChoiceEffect::ChooseUnchosenCardCopy(names))
}

/// [`ChoiceEffect::SeparatePermanents`]: "separate all [permanents `among` accepts] [`whose`]
/// controls into two piles", of which that player chooses one. The next instruction acts on the
/// pile as `those()`: "that player sacrifices all permanents in the pile of their choice".
pub const fn separate_permanents(whose: Players, among: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::SeparatePermanents {
        separator: Players::You,
        whose,
        among,
        chooser: whose,
    })
}

/// [`LeftRight::Divide`]: "each defending player divides all [creatures `among` accepts] they
/// control into a "left" pile and a "right" pile".
pub const fn divide_left_right(among: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::LeftRight(LeftRight::Divide { among }))
}

/// [`LeftRight::LabelAttackers`]: "for each [of the attackers], choose "left" or "right"".
pub const fn label_attackers(attackers: Objects) -> Effect {
    Effect::Choice(ChoiceEffect::LeftRight(LeftRight::LabelAttackers {
        attackers,
    }))
}

/// [`ChoiceEffect::SeparatePermanentsRandom`]: "starting with you, each player separates all
/// [permanents `among` accepts] they control into `piles` piles. Then each player chooses one of
/// their piles at random and sacrifices those permanents".
pub const fn sacrifice_random_pile(piles: u8, among: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::SeparatePermanentsRandom { piles, among })
}

/// [`ChoiceEffect::ChooseLandOrNonlandOpponentGuesses`]: "choose land or nonland. An opponent
/// guesses whether the top card of your library is the chosen kind. Reveal that card." An
/// [`if_else`] on [`Condition::Did`] after it reads "if they guessed right".
pub const fn guess_land_or_nonland() -> Effect {
    Effect::Choice(ChoiceEffect::ChooseLandOrNonlandOpponentGuesses)
}

/// [`ChoiceEffect::GuessChosenManaValue`]: "[player] guesses whether the card's mana value is
/// greater than `over`". An [`if_then`] on [`Condition::Did`] after it reads "if the player
/// guessed wrong" and acts on the chosen card as [`Objects::Those`].
pub const fn guess_chosen_mana_value(player: Players, over: u8) -> Effect {
    Effect::Choice(ChoiceEffect::GuessChosenManaValue { player, over })
}

/// [`Effect::ChooseAtRandom`]: one of `among` chosen at random.
pub const fn choose_at_random(among: Objects) -> Effect {
    Effect::ChooseAtRandom(among)
}

/// [`Effect::ChooseRandomUpTo`]: "[count] cards at random from [a zone]": as many different
/// objects of `among` as `count` says, all of them if there are fewer
/// ([CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)): "If an effect attempts to do
/// something impossible, it does only as much as possible." The next instruction acts on them
/// as [`Objects::Those`].
pub const fn choose_random_up_to(among: Objects, count: Amount) -> Effect {
    Effect::ChooseRandomUpTo { among, count }
}

/// [`Effect::WithSavedCount`]: `count` is found now, and every [`Amount::Carried`] in `body`
/// reads it, whatever the instructions in `body` do before that
/// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "the answer is determined
/// only once, when the effect is applied." Seasoned Pyromancer counts the cards it discarded
/// before it draws.
pub const fn with_saved_count(count: &'static Amount, body: &'static Effect) -> Effect {
    Effect::WithSavedCount(count, body)
}

/// [`Effect::LookAt`]: "[player] looks at [cards]", cards of a hidden zone
/// ([CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002)): "Hidden zones are
/// zones in which not all players can be expected to see the cards' faces." The player
/// knows them from then on; no one else learns anything.
pub const fn look_at(player: Players, cards: Objects) -> Effect {
    Effect::LookAt { player, cards }
}

/// [`Effect::FlipCoin`]: "[player] flips a coin".
pub const fn flip_coin(player: Players) -> Effect {
    Effect::FlipCoin(player)
}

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

/// "You may collect evidence X" ([`KeywordEffect::CollectEvidenceX`]), which the card follows
/// with a [`reflexive_carrying`] of the X ([`Amount::ThatMany`]).
pub const fn may_collect_evidence_x() -> Effect {
    Effect::Keyword(&KeywordEffect::CollectEvidenceX(Players::You))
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

/// [`Effect::AdditionalStepPhases`]: "you get [amount] additional [step]s after this phase"
/// (Obeka, Splitter of Seconds). Each step comes in a phase of its own ([CR 500.10]): "In that
/// case, that effect first creates the phase which normally contains that step directly after
/// the specified phase. Any other steps that phase would normally have are skipped". In another
/// player's turn it does nothing ([CR 500.10a]): "If an effect that says “you get” an additional
/// step or phase would add a step or phase to a turn other than its controller’s, no steps or
/// phases are added."
///
/// [CR 500.10]: https://yawgatog.com/resources/magic-rules/#R50010
/// [CR 500.10a]: https://yawgatog.com/resources/magic-rules/#R50010a
pub const fn additional_step_phases(step: crate::TurnStep, amount: &'static Amount) -> Effect {
    Effect::AdditionalStepPhases(step, amount)
}

/// [`Effect::Reflexive`]: "when [condition], [effect]", the reflexive triggered ability that is
/// the `ability`th of its face, counting from 0, triggering if `condition` holds as this
/// instruction is reached. `Condition::Is(those(), filter)` triggers once per matching object
/// acted on by the previous instruction, as in "when a creature card is exiled this way".
///
/// "When [condition], [effect]", said in the middle of an effect: a reflexive triggered
/// ability ([CR 603.12](https://yawgatog.com/resources/magic-rules/#R60312)): "A resolving
/// spell or ability may allow or instruct a player to take an action and create a triggered
/// ability that triggers “when [a player] [does or doesn’t]” take that action or “when
/// [something happens] this way.”" It triggers as this instruction is reached, when
/// `condition` holds then (with none, always): "a creature card was exiled this way" is
/// [`Condition::Is`] of [`Objects::Those`], which reads what the instruction before did.
/// It then waits with the other triggers and goes on the stack the next time a player
/// would receive priority, choosing its targets then, as any triggered ability does.
/// As for [`Effect::Delay`], the ability is one of its face's, written with
/// [`crate::Trigger::REFLEXIVE`] and named by its place, its controller and source are a
/// delayed ability's (CR 603.7d, CR 603.7e), and `carrying` is a number settled now that it
/// reads as [`Amount::Carried`]: Seasoned Cryomancer's "up to that many target creatures".
pub const fn reflexive(condition: Condition, ability: u8) -> Effect {
    Effect::Reflexive {
        condition: Some(condition),
        ability: AbilityIx::new(ability),
        carrying: None,
        object: None,
    }
}

/// [`reflexive`] that carries the objects `object` names as this instruction is reached, which the
/// reflexive ability reads as [`Objects::Carried`]: Gilgamesh, Master-at-Arms's "When you put
/// one or more Equipment onto the battlefield this way, you may attach one of them to a Samurai
/// you control." It triggers once
/// ([CR 603.12a](https://yawgatog.com/resources/magic-rules/#R60312a)).
pub const fn reflexive_carrying_objects(
    condition: Condition,
    ability: u8,
    object: &'static Objects,
) -> Effect {
    Effect::Reflexive {
        condition: Some(condition),
        ability: AbilityIx::new(ability),
        carrying: None,
        object: Some(object),
    }
}

/// [`reflexive`] that carries a number settled as this instruction is reached, which the
/// reflexive ability reads as [`Amount::Carried`]: Seasoned Cryomancer's "when you discard one
/// or more nonland cards this way, tap up to that many target creatures" carries the count of
/// nonland cards discarded, for [`crate::TargetSpec::up_to_carried`].
pub const fn reflexive_carrying(
    condition: Condition,
    ability: u8,
    carrying: &'static Amount,
) -> Effect {
    Effect::Reflexive {
        condition: Some(condition),
        ability: AbilityIx::new(ability),
        carrying: Some(carrying),
        object: None,
    }
}

/// [`Effect::Reflexive`] that always triggers: "when you do", after an instruction that
/// cannot fail to happen.
pub const fn reflexive_always(ability: u8) -> Effect {
    Effect::Reflexive {
        condition: None,
        ability: AbilityIx::new(ability),
        carrying: None,
        object: None,
    }
}

/// [`reflexive_always`] that carries a number settled as this instruction is reached, as
/// [`reflexive_carrying`] does: Ancient Bronze Dragon's "Roll a d20. When you do, ..., where X is
/// the result" carries [`Amount::ThatMany`].
pub const fn reflexive_always_carrying(ability: u8, carrying: &'static Amount) -> Effect {
    Effect::Reflexive {
        condition: None,
        ability: AbilityIx::new(ability),
        carrying: Some(carrying),
        object: None,
    }
}

/// [`Effect::MayPayUpTo`]: "[player] may pay [cost] up to [most] times" as it resolves
/// ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)). Follow it with
/// [`reflexive_carrying`] on [`Condition::Did`] and [`Amount::ThatMany`] for "When you pay this
/// cost one or more times, ...".
pub const fn may_pay_up_to(player: Players, cost: ManaCost, most: u8) -> Effect {
    Effect::MayPayUpTo { player, cost, most }
}

/// [`Effect::MayPayAnyTimes`]: "[player] may pay [cost] any number of times" as it resolves
/// (see CR 118.12). The player is asked again after each payment until they decline or can't
/// pay. [`Amount::ThatMany`] is the number of payments and [`Condition::Did`] is one or more, so
/// follow it with [`reflexive_carrying`] on those for "when you pay this cost one or more
/// times". The cost is mana alone.
pub const fn may_pay_any_times(player: Players, cost: ManaCost) -> Effect {
    Effect::MayPayAnyTimes {
        player,
        cost: crate::Cost::mana(cost),
    }
}

/// [`Effect::MayPayBoundedX`]: "[player] may pay {X}", where X can't be greater than `max`.
/// The X paid is read as [`Amount::ThatMany`].
pub const fn may_pay_x_at_most(player: Players, cost: ManaCost, max: &'static Amount) -> Effect {
    Effect::MayPayBoundedX { player, cost, max }
}
