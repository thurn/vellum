//! How a created token arrives, as an oracle exporter reads it.

use vellum_card::Effect;

/// `Tapped`, `TappedAndAttacking` or `WithCounters` for tokens and copies that arrive so,
/// or `None` for an untapped arrival or any other instruction.
pub(crate) fn fact(effect: &Effect) -> Option<String> {
    let (Effect::CreateTokens { arrival, .. } | Effect::CreateCopies { arrival, .. }) = *effect
    else {
        return None;
    };
    let name = match (arrival.attacking, arrival.tapped, arrival.counters) {
        (Some(_), _, _) => "TappedAndAttacking",
        (None, true, _) => "Tapped",
        (None, false, Some(_)) => "WithCounters",
        (None, false, None) => return None,
    };
    Some(name.to_owned())
}
