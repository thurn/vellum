//! Stickers: putting some on an object, and what triggers as one is
//! put on an object.

use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::render::words::{number, with_article};
use vellum_card::{Effect, Filter, Objects, StickerKind, StickerSpec, Subject, Trigger};

/// "Name sticker", "art sticker", or "sticker" for one of any kind.
pub(super) fn sticker(kind: Option<StickerKind>) -> &'static str {
    match kind {
        None => "sticker",
        Some(StickerKind::Name) => "name sticker",
        Some(StickerKind::Art) => "art sticker",
        Some(StickerKind::Ability) => "ability sticker",
        Some(StickerKind::PowerToughness) => "power and toughness sticker",
    }
}

/// "It's an art sticker", of the sticker whose placement triggered the ability.
pub(super) fn placed(kind: StickerKind, is: bool) -> String {
    let verb = if is { "it's" } else { "it isn't" };
    format!("{verb} {}", with_article(sticker(Some(kind))))
}

impl Ctx {
    /// "You may put a sticker on a nonland permanent you own".
    pub(super) fn place_sticker(
        &mut self,
        on: Objects,
        spec: &'static StickerSpec,
        then: &'static [Effect],
    ) -> String {
        let name = sticker(spec.kind);
        let what = if spec.limit > 1 {
            format!("up to {} {name}s", number(spec.limit))
        } else {
            with_article(name)
        };
        let object = if let Objects::All { zone, filter } = on {
            let kind = Kind::of_zone(zone);
            self.noun(filter, kind).indefinite(kind)
        } else {
            self.objects(on)
        };
        let (cap, free) = match spec.free_up_to {
            Some(most) => (
                format!(" with ticket cost {} or less", self.amount(*most)),
                " without paying that sticker's ticket cost",
            ),
            None => (String::new(), ""),
        };
        let mut said = vec![format!("you may put {what}{cap} on {object}{free}")];
        said.extend(then.iter().flat_map(|effect| self.effect(effect)));
        said.join(". ")
    }

    /// "Whenever you put an art sticker on a creature", or "whenever you place a sticker" for one on
    /// any object.
    pub(super) fn sticker_trigger_text(
        &mut self,
        trigger: &Trigger,
        kind: Option<StickerKind>,
        who: &str,
        third: bool,
    ) -> String {
        let what = with_article(sticker(kind));
        let object = match trigger.subject {
            Subject::A(Filter::Any) => {
                let place = if third { "places" } else { "place" };
                return format!("whenever {who} {place} {what}");
            }
            Subject::A(filter) => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            _ => self.this.clone(),
        };
        let put = if third { "puts" } else { "put" };
        format!("whenever {who} {put} {what} on {object}")
    }
}
