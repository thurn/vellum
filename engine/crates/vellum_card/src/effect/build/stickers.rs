//! Builders for stickers. "You get {TK}" is [`super::add_player_counters`] of
//! [`crate::CounterKind::Ticket`].

use crate::effect::{ChoiceEffect, Effect, Objects, Players};
use crate::{Filter, StickerKind, StickerSpec, Types};

/// [`ChoiceEffect::PlaceSticker`]: "you may put a sticker on [object]", any one sticker for its
/// ticket cost.
pub const fn may_put_sticker(on: Objects) -> Effect {
    may_put_stickers(on, &StickerSpec::ANY, &[])
}

/// [`may_put_sticker`] for one kind: "you may put an art sticker on [object]".
pub const fn may_put_sticker_of(kind: StickerKind, on: Objects) -> Effect {
    const NAME: StickerSpec = StickerSpec::of(StickerKind::Name);
    const ART: StickerSpec = StickerSpec::of(StickerKind::Art);
    const ABILITY: StickerSpec = StickerSpec::of(StickerKind::Ability);
    const SIZE: StickerSpec = StickerSpec::of(StickerKind::PowerToughness);
    let spec: &'static StickerSpec = match kind {
        StickerKind::Name => &NAME,
        StickerKind::Art => &ART,
        StickerKind::Ability => &ABILITY,
        StickerKind::PowerToughness => &SIZE,
    };
    may_put_stickers(on, spec, &[])
}

/// "You may put [stickers] on [object], then [effects]": the effects read the stickered object as
/// the one acted on and the number of stickers placed as "that many". Start them with
/// [`super::reflexive`] on [`crate::Condition::Did`] for "when you do".
pub const fn may_put_stickers(
    on: Objects,
    spec: &'static StickerSpec,
    then: &'static [Effect],
) -> Effect {
    Effect::Choice(ChoiceEffect::PlaceSticker {
        player: Players::You,
        on,
        spec,
        then,
    })
}

/// [`ChoiceEffect::ChooseLetter`]: "choose a letter. [effects]".
pub const fn choose_letter(then: &'static [Effect]) -> Effect {
    Effect::Choice(ChoiceEffect::ChooseLetter(then))
}

/// "A nonland permanent you own", whoever controls it, for an instruction to put a sticker on one.
pub const fn nonland_permanent_you_own() -> Objects {
    const NONLAND: Filter = Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        Filter::Owned(&Players::You),
    ]);
    super::permanents(NONLAND)
}
