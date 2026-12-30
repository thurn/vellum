//! The mode shape: one of a few answers, each a button, about the cards it shows.
//!
//! A decision can ask who plays first, whether to keep a hand, whether to cast a card an
//! effect offers, or what to do in a library search that offers both finding and casting.
//! Each candidate has a button that answers the decision.
//!
//! The session also asks its own ([`Mode::act`]): the ways to use a card clicked at a
//! priority, when it has several
//! ([CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b): "If the spell has
//! alternative or additional costs that will be paid as it's being cast ... the player
//! announces their intentions to pay any or all of those costs"; the engine offers each as a
//! candidate of the priority, architecture §7.2). It lies over the priority's own prompt: a
//! button answers the priority with that way, and its cancel button goes back to the
//! priority.

use vellum_card::mana::parse_mana;
use vellum_engine::card::{ManaCost, Part, Purpose};
use vellum_messages::Msg;

mod labels;

use super::held::{Clicked, Run, Step, Want, labelled};
use super::wording::{cast_caption, keyword_caption, payment_caption};
use super::{ButtonId, ButtonKind, Click, Marked, Pile, PromptButton, PromptView, ShapeBody};
use crate::protocol::{Candidate, CandidateView, CastingCost, CastingName, DecisionView};
use crate::protocol::{EvidenceView, ObjectId, Side, WayKeyword, mana_text};
use crate::script::{Mark, Subject};
use vellum_protocol::prompt::{ModeOption, ModeSelection, WayDisplay};

/// The state of a prompt of the mode shape.
#[derive(Clone, Debug)]
pub struct Mode {
    /// The purpose of the decision a button answers: the prompt's own, or the priority's
    /// under a choice of ways.
    answers: Purpose,
    /// The cards the choice is about.
    about: Vec<ObjectId>,
    /// The player whose counters the choice is about, or the attacker it labels, marked as chosen.
    counted: Option<Marked>,
    /// The piles the buttons choose between, one for each, where the choice is of a pile.
    piles: Vec<Pile>,
    buttons: Vec<PromptButton>,
    confirm: Option<u16>,
    /// A spree spell's chooser, and that of a spell choosing "one or both" or "one or more",
    /// holds every mode picked, each press toggling one, and answers them all with its Pay or
    /// Done button. So does that of a spell with a budget of pawprints, where each press adds a
    /// pick or takes one back.
    spree: bool,
    selection: Option<ModeSelection>,
    displays: Vec<WayDisplay>,
    /// It is a yes or no written over the table, not a chooser: whether to behold or reveal.
    question: bool,
}

/// The projection of a candidate needed when the player asks how to use a card.
#[derive(Clone, Debug)]
pub(super) struct Offered {
    label: Msg,
    casting: Option<Vec<CastingCost>>,
    land: bool,
    /// It unlocks a door of a Room, which a click asks about even where it is the one way to use
    /// the Room: the mana is not spent by a stray click.
    pub(super) unlocks: bool,
    /// A turn face up must be cancellable before payment reveals the card.
    pub(super) turns_face_up: bool,
    /// The evidence it collects as its cost.
    evidence: Option<EvidenceView>,
}

impl From<&CandidateView> for Offered {
    fn from(candidate: &CandidateView) -> Self {
        Self {
            label: candidate.label.clone(),
            land: matches!(candidate.option, Candidate::PlayLand { .. }),
            unlocks: matches!(candidate.option, Candidate::Unlock { .. }),
            turns_face_up: matches!(candidate.option, Candidate::TurnFaceUp { .. }),
            evidence: None,
            casting: match &candidate.option {
                Candidate::Cast { casting_costs, .. } => Some(casting_costs.clone()),
                _ => None,
            },
        }
    }
}

impl Offered {
    /// The same way with the badge of the evidence it collects.
    pub(super) fn collecting(self, evidence: Option<EvidenceView>) -> Self {
        Self { evidence, ..self }
    }

    /// Whether it casts a spell with its gift promised.
    fn gives(&self) -> bool {
        (self.casting.iter().flatten()).any(|cost| cost.kind == CastingName::Gift)
    }
}

/// A way to use a card, on the choice among them.
#[derive(Clone, Debug)]
pub enum Way {
    /// A candidate of the priority, by index.
    Offered {
        index: u16,
        level: Option<u8>,
        keyword: Option<WayKeyword>,
    },
    /// An activated ability of the card that the priority does not offer, as a planeswalker's
    /// loyalty ability that would take more loyalty than it has
    /// ([CR 606.6](https://yawgatog.com/resources/magic-rules/#R6066): "A loyalty ability
    /// with a negative loyalty cost ... can't be activated unless the permanent has at least
    /// that many loyalty counters on it"), by its
    /// [`CandidateView::nth`](crate::protocol::CandidateView::nth) and what an activation of
    /// it is called.
    Unusable {
        nth: u8,
        label: Msg,
        level: Option<u8>,
        keyword: Option<WayKeyword>,
        /// The evidence it collects as its cost.
        evidence: Option<EvidenceView>,
    },
    /// A spell or land face of the card that the priority does not offer now, such as a
    /// creature with cycling selected on the opponent's turn or without enough mana to cast
    /// it (`9-iWvWANENU 42:50.37–42:50.90`).
    UnusableFace {
        face: u8,
        label: Msg,
        /// What the cast pays in place of the mana cost, for the caption over its face.
        cost: Option<CastingCost>,
    },
}

impl Way {
    /// The keyword of the way's ability: channel, plot, foretell or suspend.
    fn keyword(&self) -> Option<WayKeyword> {
        match *self {
            Self::Offered { keyword, .. } | Self::Unusable { keyword, .. } => keyword,
            Self::UnusableFace { .. } => None,
        }
    }

    /// The button that answers with this way, which nothing enables but an offered one.
    fn button(&self, offered: &[Offered]) -> PromptButton {
        let (id, label, level) = match *self {
            Self::Offered { index, level, .. } => (
                ButtonId::Option { index },
                &offered[usize::from(index)].label,
                level,
            ),
            Self::Unusable {
                nth,
                ref label,
                level,
                ..
            } => (ButtonId::Ability { nth }, label, level),
            Self::UnusableFace {
                face, ref label, ..
            } => (ButtonId::Face { face }, label, None),
        };
        let label = level.map_or_else(|| label.clone(), super::wording::class_level);
        let mut button = labelled(id, label, matches!(id, ButtonId::Option { .. }), false);
        if matches!(*self, Self::Offered { index, .. } if offered[usize::from(index)].unlocks) {
            button.kind = ButtonKind::Unlock;
        }
        button
    }

    /// The evidence the way collects as its cost, on a badge over its face.
    fn evidence(&self, offered: &[Offered]) -> Option<EvidenceView> {
        match *self {
            Self::Offered { index, .. } => offered[usize::from(index)].evidence,
            Self::Unusable { evidence, .. } => evidence,
            Self::UnusableFace { .. } => None,
        }
    }

    /// Whether the way is a special action: plot, foretell or suspend.
    pub fn is_special_action(&self) -> bool {
        self.keyword().is_some_and(WayKeyword::is_special_action)
    }
}

/// What a click on a mode prompt did.
pub enum Chosen {
    /// Nothing.
    Same,
    /// It answers with these picks.
    Answers(Run),
    /// It closes the prompt, where it lies over another.
    Closes,
}

/// Madness defaults to declining the cast. Anchor words, sectors and instructions chosen
/// during resolution need an explicit choice.
fn default_option(purpose: Purpose, decision: &DecisionView) -> Option<usize> {
    if matches!(purpose, Purpose::Anchor | Purpose::Sector | Purpose::OneOf) {
        return None;
    }
    decision.candidates.iter().position(|c| {
        if purpose == Purpose::Madness {
            c.option == Candidate::No
        } else {
            c.option != Candidate::Pass
        }
    })
}

impl Mode {
    /// The state the mode prompt for `purpose` of `decision` opens in: a button for each
    /// candidate, in the decision's words where the table has them (the pass that declines an
    /// offer, the one cast it offers) and the candidate's own otherwise.
    pub fn open(purpose: Purpose, decision: &DecisionView) -> Mode {
        let words = &decision.prompt.words;
        let cast = |option: &Candidate| matches!(option, Candidate::Cast { .. });
        // A land offered beside the one cast leaves "Cast" alone not saying what is cast.
        let casts = (decision.candidates.iter())
            .filter(|c| cast(&c.option) || matches!(c.option, Candidate::PlayLand { .. }))
            .count();
        let first = default_option(purpose, decision);
        // The chooser puts the optional end below the choices. A mode run ends with
        // Pass, while a player declining an instruction or done removing counters answers Done.
        let end = match purpose {
            Purpose::Modes => Some(Candidate::Pass),
            Purpose::RemoveCounterKind => Some(Candidate::Done),
            Purpose::OneOf | Purpose::Vote if !words.confirm.is_empty() => Some(Candidate::Done),
            _ => None,
        };
        let pass = end.as_ref().and_then(|end| {
            decision
                .candidates
                .iter()
                .position(|c| &c.option == end)
                .map(|i| u16::try_from(i).expect("at most 64 candidates"))
        });
        let (selection, piles) = match &decision.prompt.body {
            ShapeBody::Mode {
                selection, piles, ..
            } => (selection.clone(), piles.clone()),
            _ => (None, Vec::new()),
        };
        // A yes or no shown as a chooser names its answers by what they do, not "Yes" and "No",
        // and puts neither forward: the player weighs the counters against the tokens.
        // Nor is one of several additional costs put forward (`g_Oit-lEcs4` 12:05.5).
        let which_cost = matches!(purpose, Purpose::CostChoice | Purpose::MayPayEither);
        let answers = purpose.answers_are_modes();
        let answer = |index: u16| {
            (selection.iter().flat_map(|selection| &selection.options))
                .find(|option| answers && option.candidate == Some(index))
                .map(|option| &option.label)
        };
        let mut buttons: Vec<_> = (decision.candidates.iter().enumerate())
            .filter(|(_, candidate)| Some(&candidate.option) != end.as_ref())
            .map(|(i, candidate)| {
                let index = u16::try_from(i).expect("at most 64 candidates");
                let label = match &candidate.option {
                    Candidate::Yes if purpose == Purpose::Madness => &words.yes,
                    Candidate::No if purpose == Purpose::Madness => &words.no,
                    Candidate::Pass if !words.decline.is_empty() => &words.decline,
                    _ if purpose.chooses_pile() => {
                        labels::pile_button(&piles, &words.confirm, candidate)
                    }
                    option
                        if offers_cast(purpose)
                            && cast(option)
                            && casts == 1
                            && !words.confirm.is_empty() =>
                    {
                        &words.confirm
                    }
                    _ => answer(index).unwrap_or(&candidate.label),
                };
                let mut button = labelled(
                    ButtonId::Option { index },
                    label.clone(),
                    true,
                    // Neither pile is put forward over the other (`QPaMM489gGE 1:01:24`).
                    purpose.chooses_pile()
                        || (end.is_none() && !answers && !which_cost && first == Some(i)),
                );
                button.kind = match candidate.option {
                    Candidate::Mulligan => ButtonKind::Mulligan,
                    Candidate::FreeMulligan => ButtonKind::FreeMulligan,
                    _ => ButtonKind::Other,
                };
                button
            })
            .collect();
        let displays = if offers_cast(purpose) || purpose == Purpose::Madness {
            cast_offer_displays(decision, &buttons)
        } else {
            Vec::new()
        };
        let spree = purpose == Purpose::Modes
            && selection.as_ref().is_some_and(|selection| {
                selection.spree.is_some() || selection.range || selection.budget.is_some()
            });
        let confirm = if spree {
            push_spree_actions(
                &mut buttons,
                selection.as_ref(),
                decision.cancellable,
                words,
            );
            None
        } else if end.is_some() {
            push_mode_actions(&mut buttons, pass, decision.cancellable, words)
        } else {
            None
        };
        Mode {
            answers: purpose,
            about: decision.prompt.about.clone(),
            counted: None,
            piles,
            buttons,
            confirm,
            spree,
            selection,
            displays,
            question: false,
        }
    }

    /// This choice about the counters of `player`, if it is about a player's
    /// ([`vellum_engine::card::Prompt::counters_of_player`]), who is marked as chosen.
    pub(super) fn counting(self, player: Option<Side>) -> Mode {
        let counted = player.map(|player| Marked {
            on: Subject::Player { player },
            mark: Mark::Selected,
        });
        Mode { counted, ..self }
    }

    /// The choice among the ways to use the card called `name` at priority. When each way is to
    /// cast it or play it as a land, a face stands alone or under the caption of its cost.
    pub(super) fn act(
        offered: &[Offered],
        (slot, name): (ObjectId, &Msg),
        ways: &[Way],
        cancel: &Msg,
    ) -> Mode {
        let buttons: Vec<_> = ways.iter().map(|way| way.button(offered)).collect();
        // Each way casts the card or plays it as a land, so its face says which it is.
        let faces_only = ways.iter().all(|way| match *way {
            Way::Offered { index, .. } => {
                let way = &offered[usize::from(index)];
                way.casting.is_some() || way.land
            }
            Way::UnusableFace { .. } => true,
            Way::Unusable { .. } => false,
        });
        let has_keyword = ways.iter().any(|way| way.keyword().is_some());
        // Beside a way captioned with its keyword, the card's plain cast face and its other
        // abilities stand without a label, as Kaito, Bane of Nightmares does beside ninjutsu
        // (`0VsYGs88NXA 27:51.75`) and Lion Sash's first ability does beside reconfigure's two
        // (`0VsYGs88NXA 40:00.5`). A cast with a named cost shows that cost's caption below.
        // The dimmed face that promises no gift stands beside the one that does without a label,
        // as it does when it can be cast.
        let gives = offered.iter().any(Offered::gives);
        let displays = ways
            .iter()
            .zip(&buttons)
            .filter_map(|(way, button)| {
                let level = match *way {
                    Way::Offered { level, .. } | Way::Unusable { level, .. } => level,
                    Way::UnusableFace { .. } => None,
                };
                let face = match *way {
                    Way::Offered { index, .. } => {
                        let offered = &offered[usize::from(index)];
                        offered.land
                            || (has_keyword && offered.casting.as_ref().is_none_or(Vec::is_empty))
                    }
                    Way::UnusableFace { .. } => has_keyword || gives,
                    Way::Unusable { .. } => has_keyword,
                };
                if level.is_some() || way.keyword().is_some() || ((has_keyword || gives) && face) {
                    return Some(WayDisplay {
                        button: button.id,
                        captions: (way.keyword().into_iter())
                            .map(|keyword| keyword_caption(keyword, name))
                            .collect(),
                        level,
                        evidence: way.evidence(offered),
                        label_below: false,
                    });
                }
                let evidence = way.evidence(offered);
                let ability = || WayDisplay {
                    button: button.id,
                    captions: Vec::new(),
                    level: None,
                    evidence,
                    label_below: true,
                };
                let costs = match way {
                    Way::Offered { index, .. } => {
                        let offered = &offered[usize::from(*index)];
                        offered
                            .casting
                            .as_deref()
                            .or(offered.land.then_some(&[][..]))
                    }
                    Way::UnusableFace { cost, .. } => Some(cost.as_slice()),
                    Way::Unusable { .. } => None,
                };
                let Some(costs) = costs else {
                    return evidence.map(|_| ability());
                };
                let captions: Vec<_> = costs.iter().filter_map(cast_caption).collect();
                // The badge and the line of the face say that a cast collects evidence, so Arena
                // writes nothing over it (`vYdcbVfqAvQ 29:46`).
                let evident = costs.iter().all(|cost| cost.kind == CastingName::Evidence);
                // An option without a known caption still needs its ordinary label when the
                // cost is the only way to tell it apart.
                (if costs.is_empty() {
                    faces_only
                } else {
                    !captions.is_empty() || evident
                })
                .then_some(WayDisplay {
                    button: button.id,
                    captions,
                    level,
                    evidence,
                    label_below: false,
                })
            })
            .collect();
        Mode {
            answers: Purpose::Priority,
            about: vec![slot],
            counted: None,
            piles: Vec::new(),
            confirm: None,
            spree: false,
            selection: None,
            displays,
            question: false,
            buttons: buttons
                .into_iter()
                .chain([labelled(ButtonId::Decline, cancel.clone(), true, false)])
                .collect(),
        }
    }

    /// The choice of whether to behold or reveal as the card in `slot` is cast, where that is all that
    /// tells its two ways apart, and its question: "Behold a Dragon?" with "Behold" and
    /// "Decline" (`SsXhLYvN2gk` 21:09.5). None for any other ways.
    pub(super) fn whether_to_behold_or_reveal(
        offered: &[Offered],
        slot: ObjectId,
        ways: &[Way],
    ) -> Option<(Msg, Mode)> {
        let cast = |way: &Way| match *way {
            Way::Offered { index, .. } => {
                let costs = offered[usize::from(index)].casting.as_ref()?;
                Some((index, costs))
            }
            Way::Unusable { .. } | Way::UnusableFace { .. } => None,
        };
        let [one, other] = ways else {
            return None;
        };
        let (one, other) = (cast(one)?, cast(other)?);
        let ((plain, _), (paid, costs)) = if one.1.len() < other.1.len() {
            (one, other)
        } else {
            (other, one)
        };
        let optional = costs
            .iter()
            .find(|cost| matches!(cost.kind, CastingName::Behold | CastingName::Reveal))?;
        let what = optional.mana.as_str();
        let (title, yes) = if optional.kind == CastingName::Reveal {
            (
                Msg::prompt_reveal_cost_title(what),
                Msg::prompt_reveal_cost_yes(),
            )
        } else {
            (
                Msg::prompt_behold_whether_title(what),
                Msg::prompt_behold_whether_yes(),
            )
        };
        let others = costs.iter().filter(|cost| *cost != optional);
        let plain_costs = offered[usize::from(plain)].casting.iter().flatten();
        if !others.eq(plain_costs) {
            return None;
        }
        let answer =
            |index, label, primary| labelled(ButtonId::Option { index }, label, true, primary);
        let mode = Mode {
            answers: Purpose::Priority,
            about: vec![slot],
            counted: None,
            confirm: None,
            spree: false,
            selection: None,
            displays: Vec::new(),
            piles: Vec::new(),
            question: true,
            buttons: vec![
                answer(paid, yes, true),
                answer(plain, Msg::prompt_decline(), false),
            ],
        };
        Some((title, mode))
    }

    /// A payment choice returns to the cost with one of the permanent's roles selected.
    pub(super) fn payment_role(purpose: Purpose, slot: ObjectId, mana: Msg, cancel: &Msg) -> Mode {
        let (caption, label) = payment_caption(purpose);
        let tap = ButtonId::Option { index: 0 };
        let mana_option = ButtonId::Option { index: 1 };
        Mode {
            answers: purpose,
            about: vec![slot],
            counted: None,
            piles: Vec::new(),
            confirm: None,
            spree: false,
            selection: None,
            displays: vec![WayDisplay {
                button: tap,
                captions: vec![caption],
                level: None,
                evidence: None,
                label_below: false,
            }],
            question: false,
            buttons: vec![
                labelled(tap, label, true, false),
                labelled(mana_option, mana, true, false),
                labelled(ButtonId::Decline, cancel.clone(), true, false),
            ],
        }
    }

    pub fn click(&self, click: Click) -> Chosen {
        let Click::Button { button: id } = click else {
            return Chosen::Same;
        };
        if !self.buttons.iter().any(|b| b.id == id) {
            return Chosen::Same;
        }
        match id {
            ButtonId::Option { index } => {
                Chosen::Answers(Run::new(self.answers, [Step::Index(index)]))
            }
            ButtonId::Confirm => self.confirm.map_or(Chosen::Same, |index| {
                Chosen::Answers(Run::new(self.answers, [Step::Index(index)]))
            }),
            ButtonId::Decline => Chosen::Closes,
            _ => Chosen::Same,
        }
    }

    /// What a click did to a mode prompt that lies over no other. Where exactly one mode is
    /// chosen, a press on it answers the decision and the cast goes on, for a tier as for a
    /// mode with no cost (`9NBkUDWlVXc` 32:16.0); only the modes of spree and of a range wait
    /// for a button.
    pub fn clicked(&mut self, click: Click) -> Clicked {
        if self.spree
            && let Some(selection) = &mut self.selection
            && let Click::Button { button } = click
        {
            return spree_clicked(selection, &mut self.buttons, button);
        }
        match self.click(click) {
            Chosen::Answers(run) => Clicked::Answers(run),
            Chosen::Same | Chosen::Closes => Clicked::Same,
        }
    }

    /// Arena outlines the permanent that fabricates or endures under the chooser
    /// (`SsXhLYvN2gk` 34:20). Likewise mark the creature receiving a sector, or the player
    /// losing a counter. For a villainous choice, mark the source if it is still present.
    pub fn show(&self, view: &mut PromptView) {
        let marked = self.answers.answers_are_modes()
            || matches!(self.answers, Purpose::Sector | Purpose::OneOf);
        view.marks = (self.about.iter().filter(|_| marked))
            .map(|&slot| Marked {
                on: Subject::Object { slot },
                mark: Mark::Selected,
            })
            .chain(self.counted)
            .collect();
        view.buttons.clone_from(&self.buttons);
        if self
            .displays
            .iter()
            .flat_map(|way| &way.captions)
            .any(|caption| {
                caption.casting.as_ref().is_some_and(|cost| {
                    matches!(
                        cost.kind,
                        CastingName::Kicker
                            | CastingName::Gift
                            | CastingName::Bargain
                            // Dig Up the Body (`pKgGyMU878o 33:20.0`).
                            | CastingName::Casualty
                            // Optional additional costs too, which no recording shows.
                            | CastingName::Offering
                            | CastingName::Teamwork
                    )
                })
            })
            // The chooser of a spell that may collect evidence (`vYdcbVfqAvQ 29:46`).
            || (self.displays.iter()).any(|way| way.evidence.is_some() && !way.label_below)
        {
            view.subtitle = Msg::prompt_way_options();
        }
        if self.question {
            // The card asked about waits beside the table, so none is held up.
            view.body = ShapeBody::YesNo {
                about: Vec::new(),
                places: None,
            };
            return;
        }
        view.body = ShapeBody::Mode {
            about: self.about.clone(),
            piles: self.piles.clone(),
            selection: self.selection.clone(),
            displays: self.displays.clone(),
        };
    }
}

/// A press on a spree spell's chooser: a mode's toggles it, and Pay answers with every mode
/// picked, in printed order, and then the pass that ends the choice
/// ([CR 702.172a](https://yawgatog.com/resources/magic-rules/#R702172a): "Spree means 'Choose
/// one or more modes. As an additional cost to cast this spell, pay the costs associated with
/// those modes.'"). A spell choosing "one or both" or "one or more" answers the same way with
/// its Done button.
fn spree_clicked(
    selection: &mut ModeSelection,
    buttons: &mut [PromptButton],
    button: ButtonId,
) -> Clicked {
    if let Some(left) = selection.pawprints_left() {
        return budget_clicked(selection, left, button);
    }
    match button {
        ButtonId::Option { index } => {
            let Some(mode) = (selection.options.iter()).position(|o| o.candidate == Some(index))
            else {
                return Clicked::Same;
            };
            if selection.picked[mode] != 0 {
                selection.picked[mode] = 0;
            } else if selection.picked.iter().filter(|&&n| n > 0).count()
                < usize::from(selection.remaining)
            {
                selection.picked[mode] = 1;
            } else if selection.replaces() {
                // With one mode to choose, another takes its place.
                selection.picked.fill(0);
                selection.picked[mode] = 1;
            } else {
                return Clicked::Same;
            }
            if let Some(pay) = buttons.iter_mut().find(|b| b.id == ButtonId::Confirm) {
                *pay = toggled_confirm(Some(selection));
            }
            Clicked::Changed
        }
        ButtonId::Confirm if selection.optional || selection.picked.iter().any(|&n| n > 0) => {
            // A range's modes cost nothing more, so the engine asks them as plain picks.
            let part = if selection.range {
                Part::Pick
            } else {
                Part::CostedMode
            };
            let modes = (0u64..).zip(&selection.picked).filter(|&(_, &n)| n > 0);
            let steps = modes
                .map(|(mode, _)| Step::One(part, Want::Number(mode)))
                .chain([Step::One(part, Want::Pass)]);
            Clicked::Answers(Run::new(Purpose::Modes, steps))
        }
        _ => Clicked::Same,
    }
}

/// A press on the chooser of a spell with a budget of pawprints, of which `left` are unspent: a
/// mode's adds a pick of it while it fits, the one beside it takes a pick back, and Done answers
/// with every pick in printed order, a repeated mode in a row, and then the pass that ends the
/// choice ([CR 700.2i](https://yawgatog.com/resources/magic-rules/#R7002i): "its controller can
/// choose any number of modes such that the total number of pawprint symbols listed for the
/// chosen modes is not greater than the specified number"). With the budget spent the engine
/// asks for no pass.
fn budget_clicked(selection: &mut ModeSelection, left: u8, button: ButtonId) -> Clicked {
    let mode_at = |index| {
        let at = |option: &ModeOption| option.candidate == Some(index);
        selection.options.iter().position(at)
    };
    match button {
        ButtonId::Option { index } => {
            let fits = |&mode: &usize| selection.options[mode].pawprints.unwrap_or(0) <= left;
            let Some(mode) = mode_at(index).filter(fits) else {
                return Clicked::Same;
            };
            selection.picked[mode] += 1;
            Clicked::Changed
        }
        ButtonId::Unpick { index } => {
            let Some(mode) = mode_at(index).filter(|&mode| selection.picked[mode] > 0) else {
                return Clicked::Same;
            };
            selection.picked[mode] -= 1;
            Clicked::Changed
        }
        ButtonId::Confirm => {
            let steps = (0u64..)
                .zip(&selection.picked)
                .flat_map(|(mode, &n)| std::iter::repeat_n(mode, usize::from(n)))
                .map(|mode| Step::One(Part::Pick, Want::Number(mode)))
                .chain([Step::One(Part::Pick, Want::Pass)]);
            Clicked::Answers(Run::new(Purpose::Modes, steps))
        }
        _ => Clicked::Same,
    }
}

/// An offered cast that pays a named way, such as a miracle trigger's cast for the miracle
/// cost, shows the way's caption over the card as the chooser at priority does: "Cast With"
/// over "Miracle {W}".
fn cast_offer_displays(decision: &DecisionView, buttons: &[PromptButton]) -> Vec<WayDisplay> {
    // Discover offers the face itself beside Hand, even without a cost caption
    // (92KeSu_ByBg 23:32.5). Only a legal cast has a candidate.
    let discover = decision.prompt.words.decline == Msg::prompt_discover_offer_decline();
    (decision.candidates.iter().zip(buttons))
        .filter_map(|(candidate, button)| {
            let captions = match &candidate.option {
                // The madness cost is in the prompt. The exiled card itself answers Yes.
                Candidate::Yes => Vec::new(),
                Candidate::Cast { casting_costs, .. } => {
                    let captions: Vec<_> = casting_costs.iter().filter_map(cast_caption).collect();
                    if captions.is_empty() && !discover {
                        return None;
                    }
                    captions
                }
                _ => return None,
            };
            Some(WayDisplay {
                button: button.id,
                captions,
                level: None,
                evidence: None,
                label_below: false,
            })
        })
        .collect()
}

/// Appends a spree chooser's Pay button, or the Done button of a spell choosing "one or both"
/// or "one or more", and, where the cast can be taken back, its Cancel.
fn push_spree_actions(
    buttons: &mut Vec<PromptButton>,
    selection: Option<&ModeSelection>,
    cancellable: bool,
    words: &super::Words,
) {
    buttons.push(toggled_confirm(selection));
    if cancellable {
        buttons.push(labelled(
            ButtonId::Cancel,
            words.cancel.clone(),
            true,
            false,
        ));
    }
}

/// The button that answers a chooser of toggled modes: Done for a spell choosing "one or both"
/// or "one or more", else spree's Pay. Either is dimmed until a mode is picked, except where
/// the ability chooses "up to" a number and so may choose none.
fn toggled_confirm(selection: Option<&ModeSelection>) -> PromptButton {
    match selection {
        Some(selection) if selection.range || selection.budget.is_some() => labelled(
            ButtonId::Confirm,
            Msg::prompt_done(),
            selection.optional || selection.picked.iter().any(|&n| n > 0),
            true,
        ),
        _ => spree_pay(selection),
    }
}

/// A spree chooser's Pay button: the spell's cost plus each picked mode's, as Arena's "Pay
/// {1}{U}{U}" (`iRr-GeSF0lI 24:14.0`), dimmed until a mode is picked.
fn spree_pay(selection: Option<&ModeSelection>) -> PromptButton {
    let parse = |cost: &str| parse_mana(cost).unwrap_or_default();
    let (total, picked) = selection.map_or((ManaCost::default(), false), |selection| {
        let base = selection
            .spree
            .as_deref()
            .map_or_else(ManaCost::default, parse);
        let modes = (selection.options.iter().zip(&selection.picked))
            .filter(|&(_, &n)| n > 0)
            .filter_map(|(option, _)| option.additional_cost.as_deref());
        let picked = selection.picked.iter().any(|&n| n > 0);
        (
            modes.fold(base, |total, cost| total.plus(parse(cost))),
            picked,
        )
    });
    labelled(
        ButtonId::Confirm,
        Msg::prompt_pay_cost_yes(mana_text(total)),
        picked,
        true,
    )
}

/// Appends the confirm and cancel actions for a modal spell chooser, returning the candidate
/// index that `ButtonId::Confirm` answers when passing stops optional extra mode picks.
fn push_mode_actions(
    buttons: &mut Vec<PromptButton>,
    pass: Option<u16>,
    cancellable: bool,
    words: &super::Words,
) -> Option<u16> {
    let confirm = if let Some(index) = pass {
        let label = if words.confirm.is_empty() {
            Msg::prompt_done()
        } else {
            words.confirm.clone()
        };
        buttons.push(labelled(ButtonId::Confirm, label, true, true));
        Some(index)
    } else {
        if !words.confirm.is_empty() {
            buttons.push(labelled(
                ButtonId::Confirm,
                words.confirm.clone(),
                false,
                false,
            ));
        }
        None
    };
    if cancellable {
        buttons.push(labelled(
            ButtonId::Cancel,
            words.cancel.clone(),
            true,
            false,
        ));
    }
    confirm
}

/// Whether a prompt offers to cast a card, or a copy of an encoded one, as something resolves.
fn offers_cast(purpose: Purpose) -> bool {
    matches!(purpose, Purpose::CastOffer | Purpose::CastEncodedCopy)
}
