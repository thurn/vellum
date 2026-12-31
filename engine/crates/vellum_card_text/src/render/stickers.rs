//! Stickers: putting some on an object, and what triggers as one is
//! put on an object.

use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::render::words::{number, with_article};
use vellum_card::{
    Amount, Effect, Filter, NameMetric, Objects, StickerKind, StickerSpec, Subject, Trigger,
};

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
        // Each of several stickers goes on an object chosen for it.
        if spec.limit > 1 && matches!(on, Objects::All { .. }) {
            let most = number(spec.limit);
            let among = self.stickered(on);
            let mut said = vec![format!(
                "distribute up to {most} {name}s among one or {most} {among}"
            )];
            said.extend(then.iter().flat_map(|effect| self.effect(effect)));
            return said.join(". ");
        }
        // Several on the one object that is named are put, as one is: "you may put up to two name
        // stickers on it".
        let what = if spec.limit > 1 {
            format!("up to {} {name}s", number(spec.limit))
        } else {
            with_article(name)
        };
        let object = if let Objects::All { zone, filter } = on {
            let kind = Kind::of_zone(zone);
            self.noun(filter, kind).indefinite(kind)
        } else if on == Objects::This
            && (self.trigger).is_some_and(|trigger| matches!(trigger.subject, Subject::This))
        {
            // "When this creature enters, you may put a name sticker on it."
            "it".to_owned()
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

    /// "Choose a letter. This creature gets +1/+1 until end of turn for each ...": what follows says
    /// the duration before what it counts.
    pub(super) fn choose_letter(&mut self, then: &'static [Effect]) -> String {
        const DURATION: &str = " until end of turn";
        let mut said = vec!["choose a letter".to_owned()];
        for clause in then.iter().flat_map(|effect| self.effect(effect)) {
            let split = (clause.strip_suffix(DURATION)).and_then(|c| c.split_once(" for each "));
            said.push(match split {
                Some((change, each)) => format!("{change}{DURATION} for each {each}"),
                None => clause,
            });
        }
        said.join(". ")
    }

    /// One of what `metric` counts: "unique vowel on that sticker", "name sticker on it that begins
    /// with the chosen letter". With `named`, the sentence has named this object just before.
    pub(super) fn each_on_stickers(
        &mut self,
        on: Option<&'static Objects>,
        metric: NameMetric,
        named: bool,
    ) -> String {
        let place = on.map(|on| match on {
            Objects::This if named => "it".to_owned(),
            on => self.objects(*on),
        });
        let on = |what: &str| match &place {
            Some(object) => format!("{what} on {object}"),
            None => format!("{what} placed this way"),
        };
        let read = match &place {
            Some(object) => format!("name stickers on {object}"),
            None => "that sticker".to_owned(),
        };
        match metric {
            NameMetric::UniqueVowels => format!("unique vowel on {read}"),
            NameMetric::Letter(letter) => {
                format!("{} on {read}", char::from(letter.to_ascii_lowercase()))
            }
            NameMetric::BeginsChosen => {
                format!("{} that begins with the chosen letter", on("name sticker"))
            }
            NameMetric::AtLeast(n) => {
                format!("{} with {} or more letters", on("name sticker"), number(n))
            }
            NameMetric::AtMost(n) => {
                format!("{} with {} or fewer letters", on("name sticker"), number(n))
            }
            NameMetric::Count => on("name sticker"),
        }
    }

    /// "+2/+0 for each name sticker on this Aura with seven or fewer letters": one side raised by a
    /// number for each. `None` for any other amounts.
    pub(super) fn raised_for_each_on_stickers(
        &mut self,
        power: Amount,
        toughness: Amount,
    ) -> Option<String> {
        let (counted, raises_power) = match (power, toughness) {
            (counted, Amount::Fixed(0)) => (counted, true),
            (Amount::Fixed(0), counted) => (counted, false),
            _ => return None,
        };
        let (n, one) = match counted {
            Amount::Times(n, of) => (n, *of),
            one => (1, one),
        };
        let Amount::NameStickers { on, metric } = one else {
            return None;
        };
        let (power, toughness) = if raises_power { (n, 0) } else { (0, n) };
        let each = self.each_on_stickers(on, metric, false);
        Some(format!("+{power}/+{toughness} for each {each}"))
    }

    /// "The number of u's in name stickers on this enchantment".
    pub(super) fn number_on_stickers(
        &mut self,
        on: Option<&'static Objects>,
        metric: NameMetric,
    ) -> String {
        let one = self.each_on_stickers(on, metric, false);
        let many = match metric {
            NameMetric::UniqueVowels => one.replacen("vowel", "vowels", 1),
            NameMetric::Letter(_) => one.replacen(" on ", "'s in ", 1),
            NameMetric::BeginsChosen => one
                .replacen("name sticker", "name stickers", 1)
                .replacen("begins", "begin", 1),
            NameMetric::AtLeast(_) | NameMetric::AtMost(_) | NameMetric::Count => {
                one.replacen("name sticker", "name stickers", 1)
            }
        };
        format!("the number of {many}")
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

    /// "All abilities of ability stickers on [objects]"
    /// ([`vellum_card::Modification::StickerAbilities`]).
    pub(super) fn sticker_abilities(&mut self, on: Objects) -> String {
        format!(
            "all abilities of ability stickers on {}",
            self.stickered(on)
        )
    }

    /// The objects that stickers are on, with no "each" or "all": "other permanents you own and cards
    /// in your graveyard".
    fn stickered(&mut self, on: Objects) -> String {
        match on {
            Objects::All { zone, filter } => {
                let kind = Kind::of_zone(zone);
                self.noun(filter, kind).plural(kind)
            }
            Objects::Other(on) => format!("other {}", self.stickered(*on)),
            Objects::And(one, other) => {
                format!("{} and {}", self.stickered(*one), self.stickered(*other))
            }
            on => self.objects(on),
        }
    }

    /// "The total power of all stickers on [objects]", or for the toughness, which cards name
    /// second, "those stickers' total toughness" ([`vellum_card::Amount::StickerTotal`]).
    pub(super) fn sticker_total(&mut self, on: Objects, toughness: bool) -> String {
        if toughness {
            "those stickers' total toughness".to_owned()
        } else {
            format!("the total power of all stickers on {}", self.stickered(on))
        }
    }
}
