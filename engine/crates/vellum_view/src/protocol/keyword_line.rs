//! The line of a card's text that offers a way to cast it, such as "Blitz {2}{B}" or "Kicker
//! {1}{C}", and the text of a cast that does not use that way.
//!
//! In the choice among a card's ways, Arena leaves the line out of each copy that does not use
//! it: kicker (`FHDdnadkX70 10:58.8`), dash (`mO8wiR8IHXU 24:56.8`), evoke
//! (`rjPyWNcNT_Y 17:27.3`), warp (`EyXrltZ1IBE 4:56.0`), emerge (`TbrYIs2juCw 54:26.0`),
//! impending (`6aai5sMxV1o 4:23.9`), bestow (`sybcO8S7x6A 14:21.0`), blitz
//! (`pKgGyMU878o 26:36.6`), casualty (`pKgGyMU878o 33:19.9`), gift (`yL8aHeztXdY 20:15.7`) and
//! collect evidence (`vYdcbVfqAvQ 29:46`). The keywords that no recording shows follow them.

use vellum_card_text::{render_casting_option, render_gift};
use vellum_engine::card::{CardDef, CastingOption, Castings, Face, FaceIx, OptionTrigger};
use vellum_engine::state::TriggeredAbility;
use vellum_engine::{GameTable, Layout, Observation, Opt, Zone};

use super::rules_text::printed_text;
use super::{Candidate, CandidateView, CastingName, ObjectId};

/// How the line that offers a way to cast is found in a card's text.
enum Offer {
    /// It starts with these words, and a space or a dash follows them.
    Starts(String),
    /// It has these words in it.
    Has(String),
}

impl Offer {
    /// The line that offers `option` of face `face` of `def`. None for an option that has no line
    /// of its own to leave out, or that no other cast stands beside.
    fn of(def: &CardDef, face: FaceIx, option: CastingOption) -> Option<Self> {
        match CastingName::from(option) {
            CastingName::Gift => {
                render_gift(def.face(face)).map(|gift| Self::Starts(format!("Gift {gift}")))
            }
            CastingName::Evidence => match option {
                CastingOption::Evidence(n) => {
                    Some(Self::Has(format!("you may collect evidence {n}.")))
                }
                _ => None,
            },
            // "Goblin offering": the quality comes before the keyword.
            CastingName::Offering => Some(Self::Starts(render_casting_option(def, face, option)?)),
            CastingName::MoreThanMeetsTheEye => {
                Some(Self::Starts("More Than Meets the Eye".to_owned()))
            }
            CastingName::Kicker
            | CastingName::StickerKicker
            | CastingName::Offspring
            | CastingName::Awaken
            | CastingName::Impending
            | CastingName::Evoke
            | CastingName::Dash
            | CastingName::Warp
            | CastingName::Blitz
            | CastingName::Emerge
            | CastingName::Bestow
            | CastingName::Bargain
            | CastingName::Teamwork
            | CastingName::Casualty
            | CastingName::Buyback
            | CastingName::Entwine
            | CastingName::Multikicker
            | CastingName::Squad
            | CastingName::Conspire
            | CastingName::Spectacle
            | CastingName::Surge
            | CastingName::WebSlinging
            | CastingName::Sneak
            | CastingName::Freerunning
            | CastingName::Prowl
            | CastingName::Escape => {
                let line = render_casting_option(def, face, option)?;
                let keyword = line.split([' ', '\u{2014}']).next()?;
                Some(Self::Starts(keyword.to_owned()))
            }
            _ => None,
        }
    }

    fn is(&self, line: &str) -> bool {
        match self {
            Self::Starts(words) => (line.strip_prefix(words.as_str()))
                .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\u{2014}'])),
            Self::Has(words) => line.contains(words.as_str()),
        }
    }
}

/// `rules`, or else the printed text of face `face` of `def`, without the lines that offer the
/// ways of that face for which `unused` holds. None where the text has no such line.
fn without(
    def: &CardDef,
    face: FaceIx,
    rules: Option<&str>,
    unused: impl Fn(CastingName) -> bool,
) -> Option<String> {
    let offers: Vec<Offer> = (def.face(face).casting.iter())
        .filter(|&&option| unused(option.into()))
        .filter_map(|&option| Offer::of(def, face, option))
        .collect();
    if offers.is_empty() {
        return None;
    }
    let printed = rules.is_none().then(|| printed_text(def.face_name(face)));
    let rules = rules.or(printed.as_ref()?.as_deref())?;
    let kept: Vec<_> = (rules.lines())
        .filter(|line| !offers.iter().any(|offer| offer.is(line)))
        .collect();
    (kept.len() < rules.lines().count()).then(|| kept.join("\n"))
}

/// The text of the spell in `slot` without the lines of the ways it was not cast, if it is on the
/// stack. The client dims the lines that this text leaves out, as Arena does for gift
/// (`yL8aHeztXdY 20:17.0`), bargain (`_R14oAqrau4 16:01.0`), blitz (`pKgGyMU878o 26:38.1`),
/// casualty (`pKgGyMU878o 33:20.1`) and escape (`G-0349Izc0U 5:02.0`). `rules` is the text the spell shows otherwise, where that
/// is not the printed one.
pub(super) fn declined<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    rules: Option<&str>,
) -> Option<String> {
    if obs.object(slot).zone() != Zone::Stack || !obs.knows(slot) {
        return None;
    }
    let entry = (obs.stack().iter()).find(|e| e.spell().is_some_and(|spell| spell.slot == slot))?;
    if entry.face().is_face_down() {
        return None;
    }
    let def = t.def(entry.card());
    let cast_face = def.face(entry.face());
    let used: Vec<CastingName> = (entry.costs().listed(cast_face))
        .chain(
            (entry.costs().granted(cast_face))
                .map(|index| cast_face.casting_option_with(index, t.keyed_grants())),
        )
        .map(CastingName::from)
        .collect();
    // An escape that an effect grants pays another cost than the printed line's, but the spell
    // has escaped all the same.
    let escaped = entry
        .costs()
        .pays_escape(def.face(entry.face()), t.keyed_grants());
    without(def, entry.face(), rules, |name| {
        !(used.contains(&name) || escaped && name == CastingName::Escape)
    })
}

/// Where the viewer may cast a spell in several ways, each copy of the spell leaves out the lines
/// of the ways that only the other copies use.
pub(super) fn omit_from_choices<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    options: &[Opt<L>],
    candidates: &mut [CandidateView],
) {
    let used: Vec<(ObjectId, u8, CastingName)> = (candidates.iter())
        .filter_map(|candidate| match &candidate.option {
            Candidate::Cast {
                slot,
                face,
                casting_costs,
                ..
            } => Some(casting_costs.iter().map(|cost| (*slot, *face, cost.kind))),
            _ => None,
        })
        .flatten()
        .collect();
    if used.is_empty() {
        return;
    }
    for (candidate, option) in candidates.iter_mut().zip(options) {
        if let Opt::Cast { slot, how } = *option
            && !how.face().is_face_down()
            && let Candidate::Cast {
                casting_costs,
                total_mana,
                ..
            } = &mut candidate.option
            && let Some(card) = obs.card(slot)
        {
            let (face, costs) = how.parts();
            // The captions keep the individual kicker costs. The face shows what this
            // combination costs after reductions, including on the plain copy.
            if used.contains(&(ObjectId::of(slot), face.get(), CastingName::Kicker)) {
                *total_mana = super::costs::total_mana(t, obs, slot, (face, costs));
            }
            let elsewhere = |name| {
                used.contains(&(ObjectId::of(slot), face.get(), name))
                    && casting_costs.iter().all(|cost| cost.kind != name)
            };
            if let Some(text) = without(t.def(card), face, candidate.text.as_deref(), elsewhere) {
                candidate.text = Some(text);
            }
        }
    }
}

/// The words of the ability that a way to cast a spell triggers as the spell is cast: the
/// keyword's line without its reminder text. Arena's plate says "Casualty 1" among the triggers
/// being ordered and on the stack (`pKgGyMU878o 33:25.0`, `33:28.0`). None for another ability.
pub(super) fn cast_trigger(
    t: &GameTable,
    def: &CardDef,
    face: FaceIx,
    ability: TriggeredAbility,
) -> Option<String> {
    // Past the face's own options are those that a rule change gave the spell.
    let index = (Castings::NONE
        .with_granted(&Face::EMPTY, Castings::MOST)
        .indices())
    .find(|&index| TriggeredAbility::from_casting(index) == ability)?;
    let option = def.face(face).casting_option_with(index, t.keyed_grants());
    let (OptionTrigger::Cast, _) = option.trigger()? else {
        return None;
    };
    let line = render_casting_option(def, face, option)?;
    Some(match line.split_once(" (") {
        Some((words, _)) => words.to_owned(),
        None => line,
    })
}
