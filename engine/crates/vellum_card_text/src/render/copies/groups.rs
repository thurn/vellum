//! The rules text of a copy of one of a group: a token that has the totals of the group it was chosen
//! from ([`CopyChange::GroupPowerToughness`]), and a permanent that enters as a copy of one of two
//! exiled cards ([`crate::Rewrite::CopyOneExilePair`]).

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::color_words;
use crate::effect::{Amount, ChoiceEffect, CopyChange, Effect, Objects, Players};
use crate::filter::Filter;
use crate::render::words::with_article;

/// "Its power is equal to the total power of those creatures and its toughness is equal to the total
/// toughness of those creatures", with `joint` between the two.
pub(super) fn totals(possessive: &str, joint: &str) -> String {
    format!(
        "{possessive} power is equal to the total power of those creatures{joint} {possessive} \
         toughness is equal to the total toughness of those creatures"
    )
}

impl Ctx {
    /// "Its power is ..., its toughness is ..., and it's a colorless Eldrazi creature": the totals
    /// of a group with a color, card types and a creature type that replace the copied ones.
    pub(super) fn totals_and_kind(&mut self, changes: &[CopyChange]) -> Option<String> {
        let [
            CopyChange::GroupPowerToughness,
            CopyChange::Colors(colors),
            CopyChange::SetCardTypes(types),
            CopyChange::CreatureType(subtype),
        ] = changes
        else {
            return None;
        };
        let colors = color_words(colors.read(&self.words));
        let types = super::super::words::types(*types).join(" ");
        let what = with_article(&format!("{colors} {} {types}", subtype.name()));
        Some(format!("{}, and it's {what}", totals("its", ",")))
    }

    /// "For each opponent, choose a creature that player controls. Create a token that's a copy of
    /// one of those creatures, except ...": the choice of one of the group is said with the copy.
    pub(in crate::render) fn copy_of_one_chosen(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Choice(choice @ ChoiceEffect::ChooseOneForEachPlayer { among, .. }),
            Effect::Choose {
                player: Players::You,
                among: Objects::Those,
                optional: false,
                hidden: false,
                ..
            },
            Effect::CreateCopies {
                player,
                of: of @ Objects::Those,
                count: count @ Amount::Fixed(1),
                except,
                arrival,
            },
        ] = effects
        else {
            return None;
        };
        let chosen = self.choice(choice);
        self.plural = false;
        let those = self.noun(*among, Kind::Permanent).plural(Kind::Permanent);
        let one = format!("one of those {those}");
        let copy = self.copies_created(*player, *of, Some(&one), *count, *except, **arrival);
        Some(vec![chosen, copy])
    }

    /// "As this enters, you may exile two creature cards from graveyards. If you do, it enters as a
    /// copy of one of those cards with a number of additional +1/+1 counters on it equal to the power
    /// of the other card."
    pub(in crate::render) fn copies_one_exiled(
        &mut self,
        this: &str,
        filter: Filter,
    ) -> Vec<String> {
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        vec![
            format!("as {this} enters, you may exile two {cards} from graveyards"),
            "if you do, it enters as a copy of one of those cards with a number of additional +1/+1 \
             counters on it equal to the power of the other card"
                .to_owned(),
        ]
    }
}
