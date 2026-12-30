//! The words of one term of the mana an ability adds, and of a part of an amount: "half X, rounded
//! up", "{G} for each creature you control".

use super::{combination, part_name};
use crate::effect::{Amount, PaidAmount};
use crate::mana::{ManaColor, Term};
use crate::render::Ctx;
use crate::render::words::{list, mana_set, number, symbol};

impl Ctx {
    /// An amount divided by a printed divisor, rounded down.
    pub(in crate::render) fn divided_amount(&mut self, of: Amount, by: u8) -> String {
        format!(
            "{} divided by {}, rounded down",
            self.amount(of),
            number(by)
        )
    }

    /// "Half [amount], rounded up" ([`Amount::Half`]).
    pub(in crate::render) fn half(&mut self, of: Amount, round_up: bool) -> String {
        self.fraction(of, 2, round_up)
    }

    /// "A third of [amount], rounded up" ([`Amount::Fraction`]).
    pub(in crate::render) fn fraction(
        &mut self,
        of: Amount,
        divisor: u8,
        round_up: bool,
    ) -> String {
        let whole = if let Amount::Life(players) = of {
            format!("{} life", self.possessive(players))
        } else {
            self.amount(of)
        };
        let direction = if round_up { "up" } else { "down" };
        let part = part_name(divisor);
        format!("{part} {whole}, rounded {direction}")
    }

    /// A product's terms as Oracle text lists them: "{W}{U}", "{C} and one mana of any color".
    pub(super) fn product_text(&mut self, terms: impl Iterator<Item = Term>) -> String {
        let mut parts: Vec<String> = Vec::new();
        for term in terms {
            let text = self.term(term);
            // Fixed symbols run together, as "{W}{U}" does.
            match parts.last_mut() {
                Some(last) if term.amount == Amount::Paid(PaidAmount::CountersPaid) => {
                    *last = format!("{last}, then add an additional {text}");
                }
                Some(last)
                    if last.ends_with('}') && text.starts_with('{') && !text.contains(' ') =>
                {
                    last.push_str(&text);
                }
                _ => parts.push(text),
            }
        }
        parts.join(" and ")
    }

    /// One term of a mana ability's product ([`Term`]).
    #[allow(clippy::too_many_lines, reason = "one arm per kind of mana")]
    pub(super) fn term(&mut self, term: Term) -> String {
        let count = |this: &mut Self| {
            if let Amount::Fixed(n) = term.amount {
                number(n)
            } else {
                this.amount(term.amount)
            }
        };
        let bits = match term.kinds {
            crate::mana::Kinds::Fixed(bits) => bits,
            crate::mana::Kinds::CouldProduce(filter) => {
                let count = count(self);
                return self.mana_others_could_produce(&count, "type", *filter);
            }
            crate::mana::Kinds::PaidCouldProduce => {
                let count = count(self);
                return self.mana_paid_could_produce(&count);
            }
            crate::mana::Kinds::ColorsCouldProduce(filter) => {
                let count = count(self);
                return self.mana_others_could_produce(&count, "color", *filter);
            }
            crate::mana::Kinds::ColorsNotedInDraft => {
                return format!(
                    "{} mana of any color chosen as you drafted cards named {}",
                    count(self),
                    self.name
                );
            }
            crate::mana::Kinds::CommanderIdentity => {
                return commander_colors(&count(self));
            }
            crate::mana::Kinds::ColorsOfExiledWithThis => {
                return format!("{} mana of any of the exiled card's colors", count(self));
            }
            crate::mana::Kinds::ColorsOfThis => {
                return format!("{} mana of any of {}'s colors", count(self), self.this);
            }
            crate::mana::Kinds::ColorsOfMatchingInGraveyard(filter) => {
                let count = count(self);
                return self.mana_among_graveyard(&count, *filter);
            }
            crate::mana::Kinds::ColorsAmong(filter) => {
                let count = count(self);
                return self.mana_among_permanents(&count, *filter);
            }
            crate::mana::Kinds::IfExiledWithThis(color) => {
                return format!("{} if an exiled card is that color", symbol(color));
            }
            crate::mana::Kinds::IfControlsColor(color) => {
                return format!("{} if you control a permanent of that color", symbol(color));
            }
            crate::mana::Kinds::DifferentColors => {
                return format!("{} mana of different colors", count(self));
            }
            crate::mana::Kinds::DeckColors => {
                return format!("{} mana of either of the circled colors", count(self));
            }
            crate::mana::Kinds::Chosen => return crate::render::chosen::mana(&count(self)),
            crate::mana::Kinds::LastNoted => {
                return format!("{} mana of {}'s last noted type", count(self), self.this);
            }
            crate::mana::Kinds::LastNotedOf(color) => {
                return format!("as much {} as {} noted last", symbol(color), self.this);
            }
            crate::mana::Kinds::Optional(color) => return symbol(color).to_owned(),
            crate::mana::Kinds::DevotionColor => {
                return "an amount of mana of that color equal to your devotion to that color"
                    .to_owned();
            }
        };
        let mut kinds: Vec<ManaColor> = ManaColor::ALL
            .into_iter()
            .filter(|&color| bits & (1 << color.index()) != 0)
            .collect();
        // Two colors in the order their hybrid symbol has them, as a filter land lists its
        // choices: "{G}{G}, {G}{U}, or {U}{U}".
        if matches!(
            kinds.as_slice(),
            [ManaColor::White, ManaColor::Red | ManaColor::Green]
                | [ManaColor::Blue, ManaColor::Green]
        ) {
            kinds.reverse();
        }
        if let Some(said) = self.chosen_color_term(term.amount, term.uniform && bits == 0b1_1111) {
            return said;
        }
        if let Some(said) = self.counted_removal_term(term, &kinds) {
            return said;
        }
        match (term.amount, kinds.as_slice()) {
            (Amount::Fixed(n), [kind]) => symbol(*kind).repeat(usize::from(n)),
            (Amount::Fixed(n), _) if term.uniform => mana_set(crate::ManaSet {
                colors: bits,
                amount: n,
            }),
            // Each unit of its own kind: every choice, as "{W}{W}, {W}{U}, or {U}{U}" lists.
            (Amount::Fixed(n), _) => {
                if let Some(phrase) = combination::phrase(n, &kinds) {
                    return phrase;
                }
                let each: Vec<String> = combination::every(&kinds, usize::from(n))
                    .iter()
                    .map(|choice| choice.iter().map(|&k| symbol(k)).collect::<String>())
                    .collect();
                list(&each, "or")
            }
            (Amount::Count(objects), [kind]) => {
                format!(
                    "{} for each {}",
                    symbol(*kind),
                    self.one_of_counted(*objects)
                )
            }
            (Amount::Counters(on, counter), [kind]) => {
                format!("{} {}", symbol(*kind), self.for_each_counter(on, counter))
            }
            (Amount::AllCounters(on), [kind]) => {
                format!(
                    "{} for each counter on {}",
                    symbol(*kind),
                    self.objects(*on)
                )
            }
            // "X mana in any combination of colors", for the {X} of the ability's cost.
            (Amount::X, [_, _, ..]) if !term.uniform => format!(
                "X mana in any combination of {}",
                combination::choices(&kinds)
            ),
            // "X mana in any combination of {U} and/or {R}, where X is Vivi Ornitier's power".
            (other, [_, _, ..]) if !term.uniform => format!(
                "X mana in any combination of {}, where X is {}",
                combination::choices(&kinds),
                self.amount(other)
            ),
            // Every choice of one color, as "X mana of any one color, where X is ...".
            (other, _) if term.uniform && bits == 0b1_1111 => {
                format!("X mana of any one color, where X is {}", self.amount(other))
            }
            (other, _) => format!(
                "an amount of {} equal to {}",
                kinds
                    .iter()
                    .map(|&k| symbol(k))
                    .collect::<Vec<_>>()
                    .join(" or "),
                self.amount(other)
            ),
        }
    }
}

/// What [`crate::mana::Kinds::CommanderIdentity`] says after its count.
fn commander_colors(count: &str) -> String {
    format!("{count} mana of any color in your commander's color identity")
}
