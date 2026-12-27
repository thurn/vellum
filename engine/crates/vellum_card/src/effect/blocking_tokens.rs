//! Tokens created blocking ([`Effect::CreateTokensBlocking`]).

#[cfg(doc)]
use super::Effect;
use super::{Amount, Objects, Players};
use crate::definition::CardDef;

/// What [`Effect::CreateTokensBlocking`] creates: "[player] creates [count] [token] tokens that
/// are blocking [blocking]". The tokens enter untapped and were never declared as blockers, so no
/// ability that triggers on blocking sees them (see CR 509.4). They block nothing if `blocking`
/// is no longer attacking, or attacks another player than the one who creates them (see
/// CR 509.4a), and neither does a token that is not a creature (see CR 506.3a). Brimaz, King of
/// Oreskos.
#[derive(Clone, Copy, Debug)]
pub struct BlockingTokens {
    pub player: Players,
    pub token: &'static CardDef,
    pub count: Amount,
    pub blocking: Objects,
}
