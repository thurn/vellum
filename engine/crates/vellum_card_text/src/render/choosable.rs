//! The words for a cost that only chooses an object, as Close Encounter's and Monstrous
//! Emergence's additional costs do.

use super::Ctx;
use super::filters::Kind;
use crate::ids::Zone;
use crate::{AbilityKind, Filter, Objects, Players, Words};

/// How the words for a card to choose in a hand begin.
const REVEAL: &str = "reveal ";

impl Ctx {
    /// What the payer of [`CostPart::Choose`](crate::CostPart::Choose) does: "choose a creature you
    /// control ...", or "reveal a Dragon card from your hand or choose a Dragon you control".
    pub(super) fn chooses(&mut self, objects: Objects) -> Option<String> {
        let what = self.choosable(objects)?;
        Some(if what.starts_with(REVEAL) {
            what
        } else {
            format!("choose {what}")
        })
    }

    /// The objects a cost chooses among: "a creature you control or a warped creature card you
    /// own in exile", or "a creature you control or reveal a creature card from your hand", since a
    /// card is chosen in a hand by revealing it. `None` for objects that a cost can't choose among.
    pub(super) fn choosable(&mut self, objects: Objects) -> Option<String> {
        if let Objects::And(one, other) = objects {
            let (one, other) = (self.choosable(*one)?, self.choosable(*other)?);
            // "Reveal a Dragon card from your hand or choose a Dragon you control".
            let choose = if one.starts_with(REVEAL) {
                "choose "
            } else {
                ""
            };
            return Some(format!("{one} or {choose}{other}"));
        }
        let Objects::All { zone, filter } = objects else {
            return None;
        };
        let noun = self.choice_noun(zone, filter);
        Some(if zone == Zone::Exile {
            format!("{noun} in exile")
        } else if zone == Zone::Hand {
            format!("{REVEAL}{noun} from your hand")
        } else {
            noun
        })
    }

    fn choice_noun(&mut self, zone: Zone, filter: Filter) -> String {
        let kind = if zone == Zone::Battlefield {
            Kind::Permanent
        } else {
            Kind::Card(None)
        };
        // The filter of cards in a hand asks for the payer's own, which "your hand" says.
        let filter = if let Filter::All([kinds, Filter::Whose(Players::You)]) = &filter
            && zone == Zone::Hand
        {
            *kinds
        } else {
            filter
        };
        self.noun(filter, kind).indefinite(kind)
    }
}

/// What an additional cost has its payer choose among ([`CostPart::Choose`]): "a creature you
/// control or a warped creature card you own in exile". What is only chosen comes before a card to
/// reveal, so that the text can follow "choose".
pub fn render_choosable(objects: Objects, words: &Words) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Spell)
    };
    // A hand-only pick supplies the noun for "Reveal a Dragon card."
    if let Objects::All {
        zone: Zone::Hand,
        filter,
    } = objects
    {
        return Some(ctx.choice_noun(Zone::Hand, filter));
    }
    if let Objects::And(
        &hand @ Objects::All {
            zone: Zone::Hand, ..
        },
        other,
    ) = objects
    {
        return Some(format!(
            "{} or {}",
            ctx.choosable(*other)?,
            ctx.choosable(hand)?
        ));
    }
    ctx.choosable(objects)
}
