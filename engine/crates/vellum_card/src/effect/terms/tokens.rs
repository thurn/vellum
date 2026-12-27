//! What the instructions that create tokens with a size or counters read.

use crate::counter::CounterKind;
use crate::definition::CardDef;
use crate::effect::{Amount, Players};
#[cfg(doc)]
use crate::effect::{Arrival, Effect};

/// What [`Effect::CreateSizedTokens`] creates: "[player] creates [count] X/X [token] tokens,
/// where X is [size]". `size` is read once, as the instruction begins (see CR 608.2h), and
/// each token remembers it as its X, which its characteristic-defining ability
/// ([`crate::Ability::sized_by_x`], which `token` must have) makes its power and toughness
/// (see CR 111.3: "The spell or ability that creates a token may define the values of any
/// number of characteristics for the token. This becomes the token's "text." The
/// characteristic values defined this way are the token's copiable values."). A copy of
/// the token copies that X. Shark Typhoon's Shark, Hydra Broodmaster's Hydras, Grakmaw,
/// Skyclave Ravager's Hydra and Quartzwood Crasher's Dinosaur.
#[derive(Clone, Copy, Debug)]
pub struct SizedTokens {
    pub player: Players,
    pub token: &'static CardDef,
    pub count: Amount,
    pub size: Amount,
}

/// What [`Effect::CreateTokensWithCounters`] creates: "[player] creates [count] [token] tokens,
/// then puts [counters] [kind] counters on each of them". `count` and `counters` are both read
/// as the instruction begins, so that `counters` may be [`Amount::ThatMany`] of the instruction
/// before. The tokens enter without the counters, and then the counters are put on them: this
/// differs from [`Arrival::counters`], whose tokens enter with theirs (see CR 122.6). A 0/0
/// token given none dies as state-based actions are next checked (see CR 704.5f). Intrude on the
/// Mind's Thopter.
#[derive(Clone, Copy, Debug)]
pub struct CounteredTokens {
    pub player: Players,
    pub token: &'static CardDef,
    pub count: Amount,
    pub kind: CounterKind,
    pub counters: Amount,
}
