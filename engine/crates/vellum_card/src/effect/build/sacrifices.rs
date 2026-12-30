//! Builders for instructions to sacrifice permanents.

use crate::KeepEffect;
use crate::characteristics::Types;
use crate::effect::{Amount, Effect, Objects, Players};
use crate::filter::Filter;

/// [`Effect::Sacrifice`]: "sacrifice [permanents]". Each one's controller does
/// ([CR 701.21a](https://yawgatog.com/resources/magic-rules/#R70121a)): "To sacrifice a permanent,
/// its controller moves it from the battlefield directly to its owner's graveyard."
///
/// "Sacrifice it" and "you may sacrifice it" are said to you, so [`Objects::This`],
/// [`Objects::TriggeredOn`], [`Objects::AttachedTo`], [`Objects::ChosenPermanent`] and
/// [`Objects::Granter`] name the permanent only while you control it. For "its controller sacrifices it", whoever that is by then, wrap the
/// reference: `Objects::Matching(&Objects::TriggeredOn, Filter::Any)`.
pub const fn sacrifice(objects: Objects) -> Effect {
    Effect::Sacrifice(objects)
}

/// [`Effect::SacrificeChosen`]: "[player] sacrifices [count] [permanents the filter accepts] of
/// their choice". Each chooses that many they control that the filter accepts, or all when they
/// control no more, in turn order, and then all are sacrificed at once (CR 101.4, CR 701.21a).
/// Barter in Blood's "Each player sacrifices two creatures of their choice", and annihilator's.
pub const fn sacrifice_chosen(player: Players, filter: Filter, count: u8) -> Effect {
    Effect::SacrificeChosen {
        player,
        filter,
        count: Amount::Fixed(count),
        distinct_types: Types::NONE,
        other: false,
    }
}

/// [`Effect::SacrificeChosen`] of "another [permanent the filter accepts]": never the
/// ability's own source, as Gut, True Soul Zealot's "sacrifice another creature or an artifact".
/// For a filter that is `Filter::AnyOf`, "another" modifies the first alternative only, so the
/// source can still be chosen as one of the others.
pub const fn sacrifice_another(player: Players, filter: Filter) -> Effect {
    Effect::SacrificeChosen {
        player,
        filter,
        count: Amount::Fixed(1),
        distinct_types: Types::NONE,
        other: true,
    }
}

/// [`Effect::SacrificeChosen`] of a share: "[player] sacrifices half the [permanents the filter
/// accepts] they control of their choice, rounded down". `theirs` counts the filter's permanents
/// that each of them controls, `Amount::Count(&permanents_controlled_by(&Players::ThatPlayer,
/// filter))`, which a const fn cannot build from the filter.
pub const fn sacrifice_half(
    player: Players,
    filter: Filter,
    theirs: &'static Amount,
    round_up: bool,
) -> Effect {
    Effect::SacrificeChosen {
        player,
        filter,
        count: Amount::Half {
            of: theirs,
            round_up,
        },
        distinct_types: Types::NONE,
        other: false,
    }
}

/// [`Effect::SacrificeChosen`] of a tenth (or any other `1/divisor`): "[player] sacrifices a
/// tenth of the [permanents the filter accepts] they control of their choice, rounded up".
/// Like [`sacrifice_half`], `theirs` counts the filter's permanents that each of them controls.
/// Legate Lanius, Caesar's Ace decimates with it.
pub const fn sacrifice_fraction(
    player: Players,
    filter: Filter,
    theirs: &'static Amount,
    divisor: u8,
    round_up: bool,
) -> Effect {
    Effect::SacrificeChosen {
        player,
        filter,
        count: Amount::Fraction {
            of: theirs,
            divisor,
            round_up,
        },
        distinct_types: Types::NONE,
        other: false,
    }
}

/// Sacrifice one permanent of each listed type, assigning a different permanent to each type.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a u16 has at most sixteen set bits"
)]
pub const fn sacrifice_one_of_each_type(player: Players, types: Types) -> Effect {
    Effect::SacrificeChosen {
        player,
        filter: Filter::Any,
        count: Amount::Fixed(types.0.count_ones() as u8),
        distinct_types: types,
        other: false,
    }
}

/// [`crate::ChoiceEffect::SacrificeInChosenOrder`]: "Choose an order for the types of [filters]. Each [player]
/// sacrifices one of the first type, two of the second, ...".
pub const fn sacrifice_in_chosen_order(players: Players, filters: &'static [Filter]) -> Effect {
    Effect::Choice(crate::ChoiceEffect::SacrificeInChosenOrder { players, filters })
}

/// [`crate::CounterChoice::PutCounterSacrificeRest`]: "each [player] puts a [kind] counter on a
/// [permanent] they control and sacrifices the rest".
pub const fn put_counter_and_sacrifice_rest(
    players: Players,
    among: Filter,
    kind: crate::CounterKind,
) -> Effect {
    Effect::Choice(crate::ChoiceEffect::Counters(
        crate::CounterChoice::PutCounterSacrificeRest {
            players,
            among,
            kind,
        },
    ))
}

/// [`crate::KeepEffect::Exactly`]: "each [player] chooses [count] [permanents] they control,
/// then sacrifices the rest". A player with that many or fewer keeps them all and isn't asked.
/// Razia's Purification.
pub const fn keep_and_sacrifice_rest(players: Players, among: Filter, count: u8) -> Effect {
    Effect::Keep(KeepEffect::Exactly {
        players,
        among,
        count,
    })
}
