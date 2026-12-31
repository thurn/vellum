//! Builders for what each player does apart: what each loses to a destroy or sacrifices.

use crate::CounterKind;
use crate::Zone;
use crate::effect::{ChoiceEffect, Effect, JointChoice, LinkedChoice, Objects, Players};
use crate::filter::Filter;
use crate::index::AbilityIx;
use crate::prompt::{Prompt, Purpose};

/// [`JointChoice::OfferEach`]: "[players] may [action]. For each who does, [reward]".
pub const fn offer_each(
    players: Players,
    action: &'static Effect,
    per_acceptance: &'static Effect,
) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::OfferEach {
        players,
        action,
        per_acceptance,
    }))
}

/// [`JointChoice::DistinctPlayers`]: "choose a player. [They do the first]. Choose a second player to
/// [do the second]", where each instruction calls its player [`Players::ThatPlayer`].
pub const fn distinct_players(effects: &'static [Effect]) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::DistinctPlayers(effects)))
}

/// [`JointChoice::NoStrongerThanYours`]: "choose a [permanent] you control, then each opponent
/// chooses a [permanent] they control with equal or lesser power".
pub const fn choose_no_stronger(among: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::NoStrongerThanYours(among)))
}

/// [`JointChoice::OwnThenOwn`]: "[first] chooses a [permanent] they control, then [then] chooses a
/// [permanent] they control". The next instruction acts on both as [`Objects::Those`].
pub const fn choose_own_then_own(first: Players, then: Players, among: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::OwnThenOwn {
        first,
        then,
        among,
    }))
}

/// [`JointChoice::BalanceDiscardingFirst`]: "each player chooses a number of lands they control
/// equal to the number of lands controlled by the player who controls the fewest, then sacrifices
/// the rest. Players discard cards and sacrifice creatures the same way".
pub const fn balance_discarding_first() -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::BalanceDiscardingFirst))
}

/// [`JointChoice::CountersOnChosen`] on the player's own: "[players] put [count] [kind] counters
/// on a [permanent] they control". Each of them puts their own.
pub const fn puts_counters_on_own(
    players: Players,
    among: Filter,
    kind: CounterKind,
    count: u8,
) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::CountersOnChosen {
        players,
        among,
        prompt: Prompt::new(Purpose::Choose),
        own: true,
        kind,
        count,
    }))
}

/// [`JointChoice::CountersOnChosen`] on anyone's: "[players] chooses a [permanent] and puts
/// [count] [kind] counters on it".
pub const fn puts_counters_on_chosen(
    players: Players,
    among: Filter,
    kind: CounterKind,
    count: u8,
) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::CountersOnChosen {
        players,
        among,
        prompt: Prompt::new(Purpose::PutCounterOn),
        own: false,
        kind,
        count,
    }))
}

/// [`ChoiceEffect::PhaseOutUnchosen`]: "starting with you, each player chooses up to [keep]
/// permanents they control. All permanents other than [except] that weren't chosen this way phase
/// out".
pub const fn phase_out_unchosen(keep: u8, except: Objects) -> Effect {
    Effect::Choice(ChoiceEffect::PhaseOutUnchosen { keep, except })
}

/// [`JointChoice::CollectEach`]: each player, starting with `first`, picks one of `among`, for
/// the next instruction to act on as [`Objects::Those`].
pub const fn collect_each(first: Players, among: &'static Objects, prompt: Prompt) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::CollectEach {
        first,
        among,
        prompt,
        controllers_may: false,
    }))
}

/// [`collect_each`] where each player may pick any of theirs or none.
pub const fn controllers_may_collect(
    first: Players,
    among: &'static Objects,
    prompt: Prompt,
) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::CollectEach {
        first,
        among,
        prompt,
        controllers_may: true,
    }))
}

/// [`JointChoice::DrawThenGain`]: "[players] may draw up to `max` cards", then each gains
/// `drawn` life per card drawn and `short` life per card not drawn.
pub const fn draw_then_gain(players: Players, max: u8, drawn: u8, short: u8) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::DrawThenGain {
        players,
        max,
        drawn,
        short,
    }))
}

/// [`JointChoice::DrawThenOffer`]: "draw a card, then each of [players] may draw a card. Whenever a
/// card is drawn this way, [the reflexive ability at `then`]".
pub const fn draw_then_offer(players: Players, then: u8) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::DrawThenOffer {
        players,
        then: AbilityIx::new(then),
    }))
}

/// [`JointChoice::TapOneForEach`]: "for each [player], tap up to one untapped [permanent `among`
/// accepts]. When you do, [the reflexive ability at `then`]". `among` says whose permanents they
/// are, and that they are untapped goes without saying.
pub const fn tap_one_for_each(players: Players, among: Filter, then: u8) -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::TapOneForEach {
        players,
        among,
        then: AbilityIx::new(then),
    }))
}

/// [`ChoiceEffect::SacrificeByFilters`]: "[players] sacrifices a [filter] and a [filter] of
/// their choice".
pub const fn sacrifice_by_filters(players: Players, filters: &'static [Filter]) -> Effect {
    Effect::Choice(ChoiceEffect::SacrificeByFilters { players, filters })
}

/// [`ChoiceEffect::PayItsManaCostOrSacrifice`]: "[players] sacrifices the [permanent `among`
/// accepts] they control unless they pay its mana cost".
pub const fn pay_its_mana_cost_or_sacrifice(players: Players, among: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::PayItsManaCostOrSacrifice { players, among })
}

/// [`ChoiceEffect::ShuffleThenRevealOne`]: "each player shuffles all [shuffled] they own into
/// their library. Each player who shuffled a nontoken one reveals until a [matching] card and
/// puts it onto the battlefield, and the rest on the bottom in a random order."
pub const fn shuffle_then_reveal_one(shuffled: &'static Filter, matching: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::Linked(LinkedChoice::ShuffleThenRevealOne {
        shuffled,
        matching,
    }))
}

/// [`ChoiceEffect::ExileByCardType`]: "exile up to one card of each card type from [player]'s
/// [zone]".
pub const fn exile_by_card_type(player: Players, zone: Zone) -> Effect {
    Effect::Choice(ChoiceEffect::Linked(LinkedChoice::ExileByCardType {
        player,
        zone,
    }))
}

/// [`ChoiceEffect::RevealForDestroyed`], after an instruction that destroys: "For each
/// permanent destroyed this way, its controller reveals cards from the top of their library
/// until [a `matching` card] is revealed and exiles that card. Those players put the exiled
/// cards onto the battlefield, then shuffle."
pub const fn reveal_for_destroyed(matching: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::RevealForDestroyed { matching })
}

/// [`JointChoice::ShuffleSearchers`]: "Then each player who searched a library this way shuffles."
pub const fn shuffle_searchers() -> Effect {
    Effect::Choice(ChoiceEffect::Joint(JointChoice::ShuffleSearchers))
}
