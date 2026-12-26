//! The wordings of "for each color" ([`Effect::ForEachColor`]): the instruction, the condition
//! that counts what it put counters on, and the prompt of each of its choices.

use super::Ctx;
use super::arrival::render_counters;
use super::filters::Kind;
use super::words::number;
use crate::characteristics::Colors;
use crate::counter::CounterKind;
use crate::effect::{Amount, Comparison, Effect, Objects};
use crate::filter::Filter;

/// What the text of [`Filter::Chosen`] of a color says after its noun.
const CHOSEN: &str = " of the chosen color";

/// "A white Dragon": what a choice among the permanents `filter` accepts takes for the color at
/// `place` among white, blue, black, red and green ([`crate::Purpose::ChooseOfColor`]). Whose it
/// is goes unsaid, as the prompt shows it.
pub fn render_permanent_of_color(filter: Filter, place: u16, words: &crate::Words) -> String {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(crate::AbilityKind::Spell)
    };
    let mut noun = ctx.noun(filter, Kind::Permanent);
    if let Some(color) = Colors::NAMES.get(usize::from(place)) {
        noun.first_adjective(&color.to_lowercase());
    }
    let said = noun.indefinite(Kind::Permanent).replace(CHOSEN, "");
    said.replace(" you control", "")
}

impl Ctx {
    /// "For each color, put a +1/+1 counter on a Dragon you control of that color."
    pub(super) fn for_each_color(&mut self, body: &Effect) -> Vec<String> {
        let Effect::Sequence(
            [
                Effect::Choose {
                    among: Objects::All { filter, .. },
                    ..
                },
                Effect::AddCounters {
                    kind,
                    count: Amount::Fixed(n),
                    ..
                },
            ],
        ) = *body
        else {
            return vec!["for each color, [instruction]".to_owned()];
        };
        let noun = self.noun(*filter, Kind::Permanent);
        let one = noun.indefinite(Kind::Permanent);
        let one = one.replace(CHOSEN, " of that color");
        let several = noun.plural(Kind::Permanent).replace(CHOSEN, "");
        let several = several.replace(" you control", "");
        self.put_for_colors = Some((counters(*kind), several));
        vec![format!(
            "for each color, put {} on {one}",
            render_counters(*kind, *n)
        )]
    }

    /// "You put +1/+1 counters on five Dragons this way", of a count of what an
    /// [`Effect::ForEachColor`] before put counters on.
    pub(super) fn put_on_this_way(
        &self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (counters, permanents) = self.put_for_colors.as_ref()?;
        let (
            Amount::Count(Objects::Those),
            Comparison::AtLeast | Comparison::Equal,
            Amount::Fixed(n),
        ) = (left, comparison, right)
        else {
            return None;
        };
        let n = number(n);
        Some(format!("you put {counters} on {n} {permanents} this way"))
    }
}

/// "+1/+1 counters".
fn counters(kind: CounterKind) -> String {
    format!("{} counters", kind.name())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Subtype;
    use crate::continuous::ChosenKind;
    use crate::effect::Players;

    /// "Choose a white Dragon." The article follows the color, and the player is unsaid.
    #[test]
    fn a_choice_for_a_color_names_the_color_first() {
        const DRAGON: Filter = Filter::All(&[
            Filter::Subtype(Subtype::Dragon),
            Filter::Whose(&Players::You),
            Filter::Chosen(ChosenKind::Color),
        ]);
        let said = |place| render_permanent_of_color(DRAGON, place, &crate::Words::NONE);
        assert_eq!(said(0), "a white Dragon");
        assert_eq!(said(4), "a green Dragon");
    }

    #[test]
    fn several_kinds_of_arrival_counter_are_a_list() {
        let mut ctx = Ctx::bare(crate::AbilityKind::Spell);
        let (hexproof, plus) = (
            (CounterKind::Hexproof, Amount::Fixed(1)),
            (CounterKind::PlusOne, Amount::Fixed(2)),
        );
        assert_eq!(
            ctx.arrival_counters(&[hexproof, plus]),
            "a hexproof counter and two +1/+1 counters"
        );
        assert_eq!(
            ctx.arrival_counters(&[
                hexproof,
                plus,
                (CounterKind::Indestructible, Amount::Fixed(1))
            ]),
            "a hexproof counter, two +1/+1 counters, and an indestructible counter"
        );
    }
}
