//! What a copy exception makes of the copy all at once: a creature of one size, color and type, or a
//! copy that gains a keyword the permanent it copies lacks ([`crate::Rewrite::EnterAsCopyGaining`]).

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words;
use crate::ability::{CounterKeyword, counter_keyword};
use crate::characteristics::Types;
use crate::effect::CopyChange;
use crate::filter::Filter;
use crate::index::ExceptIx;
use crate::render::words::with_article;

impl Ctx {
    /// "Except it's a 6/6 green Dinosaur creature with trample", which keeps no other color, card
    /// type or creature type.
    pub(super) fn creature_instead(&self, changes: &[CopyChange]) -> Option<String> {
        let [
            CopyChange::PowerToughness(p, t),
            CopyChange::Colors(colors),
            CopyChange::SetCardTypes(Types::CREATURE),
            CopyChange::CreatureType(subtype),
            CopyChange::AddKeywords(keywords),
        ] = changes
        else {
            return None;
        };
        let colors = words::color_words(colors.read(&self.words));
        let what = with_article(&format!("{p}/{t} {colors} {} creature", subtype.name()));
        let keywords = words::list(&words::keywords(*keywords), "and");
        Some(format!("{what} with {keywords}"))
    }

    /// "You may have this creature enter as a copy of any creature on the battlefield, except it has
    /// vanishing 3 if that creature doesn't have vanishing."
    pub(in crate::render) fn copy_gaining(
        &mut self,
        of: Filter,
        except: ExceptIx,
        unless: CounterKeyword,
    ) -> String {
        let copy = self.plain_copy(of);
        let that = self.noun(of, Kind::Permanent).singular(Kind::Permanent);
        let keyword = unless.name();
        let number = self.face.and_then(|face| {
            (face.excepts.get(except.index())?.0.iter()).find_map(|change| {
                let CopyChange::Has(ix) = *change else {
                    return None;
                };
                let replacement = face.grants.get(ix.index())?.replacement()?;
                counter_keyword(replacement).map(|(_, n)| n)
            })
        });
        let gained = number.map_or_else(|| keyword.to_owned(), |n| format!("{keyword} {n}"));
        format!("{copy}, except it has {gained} if that {that} doesn't have {keyword}")
    }

    /// "As long as the top card of your graveyard is a creature card, this creature has the full text
    /// of that card and has the text “{2}: Discard a card.”"
    /// ([`crate::Modification::FullTextOfGraveyardTop`]).
    pub(in crate::render) fn full_text_of_graveyard_top(
        &mut self,
        who: &str,
        card: Filter,
        with: ExceptIx,
    ) -> String {
        let kind = Kind::Card(None);
        let card = self.noun(card, kind).indefinite(kind);
        let given = self.face.and_then(|face| {
            (face.excepts.get(with.index())?.0.iter()).find_map(|change| {
                let CopyChange::Has(ix) = *change else {
                    return None;
                };
                face.grants.get(ix.index())
            })
        });
        let text = given.map_or_else(String::new, |ability| {
            format!(" and has the text {}", self.quoted(ability))
        });
        format!(
            "as long as the top card of your graveyard is {card}, {who} has the full text of that \
             card{text}"
        )
    }
}
