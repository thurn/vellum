//! How a created token arrives, as an oracle exporter reads it.

use vellum_card::Effect;

/// `Tapped`, `TappedAndAttacking` or `WithCounters` for tokens and copies that arrive so,
/// or `None` for an untapped arrival or any other instruction.
pub(crate) fn fact(effect: &Effect) -> Option<String> {
    let arrival = if let Effect::CreateTokens { arrival, .. } = effect {
        arrival
    } else if let Effect::CreateCopies { arrival, .. } = effect {
        arrival
    } else {
        return None;
    };
    let name = match (
        arrival.attacking,
        arrival.tapped,
        arrival.counters.is_empty(),
    ) {
        (Some(_), _, _) => "TappedAndAttacking",
        (None, true, _) => "Tapped",
        (None, false, false) => "WithCounters",
        (None, false, true) => return None,
    };
    Some(name.to_owned())
}
