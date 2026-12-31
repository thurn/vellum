//! Triggers on a sticker being put on an object.

use super::{Act, Acts, Subject, Trigger, TriggerEvent};
use crate::StickerKind;
use crate::effect::Players;

impl Trigger {
    /// "Whenever [player] puts a[n] [kind] sticker on [subject]" (see CR 123.3), of any kind
    /// without one. `whose` is the player who puts it, whoever controls the object, and the
    /// subject is that object. It triggers once for each sticker placed, and not for one that moves
    /// to a new zone with its object (see CR 123.5). [`crate::Condition::PlacedSticker`] asks which
    /// kind it was, even once the object has left. An ability that works in a graveyard says so
    /// with `.in_zones(ZoneSet::GRAVEYARD)`.
    pub const fn puts_sticker(
        whose: Players,
        kind: Option<StickerKind>,
        subject: Subject,
    ) -> Trigger {
        let acts = match kind {
            Some(kind) => Acts::of(Act::places_sticker(kind)),
            None => Acts::STICKERS,
        };
        Trigger::of(TriggerEvent::Acts(acts), subject).whose(whose)
    }

    /// "Whenever you put a sticker on this": [`Trigger::puts_sticker`] of any kind.
    pub const STICKERED: Trigger = Trigger::puts_sticker(Players::You, None, Subject::This);
}
