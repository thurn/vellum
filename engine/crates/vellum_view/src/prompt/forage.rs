//! The question of forage: which of its two ways to pay, and with what, as one prompt.
//!
//! [CR 701.61a](https://yawgatog.com/resources/magic-rules/#R70161a): "To forage means “Exile
//! three cards from your graveyard or sacrifice a Food.”" The engine asks for a way and then
//! for its objects. The player sees one line over the table with the Foods and their graveyard
//! outlined, as in Arena (`yL8aHeztXdY` 27:08.7, `fsCskc9PJC4` 33:15): a click on a Food picks
//! it, and one on the graveyard opens a browser of its cards. The answer is a run of the way
//! and its objects.
//!
//! A cost of "forage or pay {B}" asks first whether to forage, with a button for each.

use vellum_engine::card::{CostPart, Part, Purpose};
use vellum_engine::{Layout, SlotId as _};
use vellum_messages::Msg;

use super::held::{Clicked, Run, Step, Table, Want, labelled};
use super::pick::Pile;
use super::wording::{counted, zone_tab};
use super::{ButtonId, Click, Lies, Marked, PromptButton, PromptView, ShapeBody};
use crate::protocol::{Candidate, DecisionView, ObjectId, Side, ZoneName};
use crate::script::{Mark, Subject};

/// The numbers the engine gives forage's two ways.
const EXILE: u64 = 0;
const SACRIFICE: u64 = 1;

/// The cards that the first way exiles.
const CARDS: usize = 3;

/// The viewer's graveyard, whose button opens the browser.
const GRAVEYARD: Lies = Lies {
    player: Side::YOU,
    zone: ZoneName::Graveyard,
};

const OPEN_GRAVEYARD: ButtonId = ButtonId::ShowZone {
    player: GRAVEYARD.player,
    zone: GRAVEYARD.zone,
};

/// The state of the question of forage.
#[derive(Clone, Debug)]
pub struct Forage {
    /// The purpose of the open decision: an effect's question, a choice of costs, or the first
    /// object of a mana ability's cost.
    purpose: Purpose,
    stage: Stage,
    /// What the line over the table asks.
    title: Msg,
    /// The Foods that can be sacrificed; none where that way can't be paid.
    foods: Vec<ObjectId>,
    /// The cards of the graveyard from the top down, those a click can pick, and the order the
    /// engine takes them in; none where that way can't be paid.
    graveyard: Option<(Vec<ObjectId>, Vec<ObjectId>, Pile)>,
    /// The other costs that can be paid in place of forage: each one's number and its button's
    /// words.
    others: Vec<(u64, Msg)>,
    /// The button that ends the line: Decline for an effect, or Cancel for a cost whose spell
    /// or ability can still be taken back.
    end: Option<(ButtonId, Msg)>,
    cancel: Msg,
}

/// What the prompt shows.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Stage {
    /// Whether to forage or to pay another cost.
    Costs,
    /// The line over the table, with the Food picked.
    Line(Option<ObjectId>),
    /// The graveyard's cards, with those picked.
    Browser(Vec<ObjectId>),
}

impl Forage {
    /// The state of the question of forage that `decision`, the open decision on `table`, asks,
    /// if it asks one.
    pub fn open<L: Layout>(
        table: &Table<'_, L>,
        purpose: Purpose,
        decision: &DecisionView,
    ) -> Option<Forage> {
        let d = table.d?;
        let costs = match purpose {
            Purpose::Forage | Purpose::ForageCost => &[][..],
            Purpose::CostChoice => {
                let costs = vellum_engine::cost_alternatives(table.shown, table.t);
                CostPart::OneOf(costs).is_forage().then_some(costs)?
            }
            _ => return None,
        };
        let cards = table.laid_out(GRAVEYARD, 0);
        let slots = |on: ZoneName| {
            move |slot: &ObjectId| table.object(*slot).is_some_and(|object| object.zone == on)
        };
        let numbers: Vec<u64> = (decision.candidates.iter())
            .filter_map(|c| match c.option {
                Candidate::Number { n } => Some(n),
                _ => None,
            })
            .collect();
        let (takes, foods) = if purpose == Purpose::ForageCost {
            // The candidates are the objects themselves, one for each set of alike ones.
            let offered = super::held::offered(decision);
            let from =
                |zone| -> Vec<ObjectId> { offered.iter().copied().filter(slots(zone)).collect() };
            let mut foods = from(ZoneName::Battlefield);
            foods.extend(table.stand_ins(&foods).into_iter().map(|(slot, _)| slot));
            (table.takes(&cards, &from(ZoneName::Graveyard)), foods)
        } else {
            let words = (table.shown.stack().last()).map_or(vellum_card::Words::NONE, |entry| {
                table.shown.entry_words(entry)
            });
            let [_, foods] = vellum_engine::forage_objects(table.shown, table.t, d.player, &words);
            let foods = foods.sorted(|slot| slot).into_iter();
            let foods = foods.map(|slot| ObjectId(slot.num())).collect();
            let either = |way: u64, objects: Vec<ObjectId>| {
                if numbers.contains(&way) {
                    objects
                } else {
                    Vec::new()
                }
            };
            (either(EXILE, cards.clone()), either(SACRIFICE, foods))
        };
        let others: Vec<(u64, Msg)> = (costs.iter().zip(0u64..))
            .skip(2)
            .filter(|(_, number)| numbers.contains(number))
            .map(|(cost, number)| {
                let cost = vellum_card::render::render_cost(cost);
                (number, Msg::prompt_additional_cost_pay(cost))
            })
            .collect();
        let foraged = !takes.is_empty() || !foods.is_empty();
        let cancel = Msg::prompt_cancel();
        Some(Forage {
            purpose,
            stage: if others.is_empty() && foraged {
                Stage::Line(None)
            } else {
                Stage::Costs
            },
            title: if purpose == Purpose::Forage {
                Msg::prompt_forage_title()
            } else {
                Msg::prompt_forage_cost_title()
            },
            foods,
            graveyard: (!takes.is_empty()).then(|| {
                let pile = Pile::of(table, &cards);
                (cards, takes, pile)
            }),
            others,
            end: if purpose == Purpose::Forage {
                Some((ButtonId::Decline, Msg::prompt_decline()))
            } else {
                (decision.cancellable).then(|| (ButtonId::Cancel, cancel.clone()))
            },
            cancel,
        })
    }

    pub fn click(&mut self, click: Click) -> Clicked {
        let declines = self.stage_declines();
        match (&mut self.stage, click) {
            (
                _,
                Click::Button {
                    button: ButtonId::Decline,
                },
            ) if declines => {
                Clicked::Answers(Run::new(self.purpose, [Step::One(Part::Pick, Want::Done)]))
            }
            (
                Stage::Costs,
                Click::Button {
                    button: ButtonId::Option { index },
                },
            ) => self.choose_cost(index),
            (
                Stage::Line(picked),
                Click::On {
                    on: Subject::Object { slot },
                },
            ) if self.foods.contains(&slot) => {
                *picked = (*picked != Some(slot)).then_some(slot);
                Clicked::Changed
            }
            (
                Stage::Line(_),
                Click::Button {
                    button: OPEN_GRAVEYARD,
                },
            ) if self.graveyard.is_some() => {
                self.stage = Stage::Browser(Vec::new());
                Clicked::Changed
            }
            (
                Stage::Line(Some(food)),
                Click::Button {
                    button: ButtonId::Confirm,
                },
            ) => {
                let on = Subject::Object { slot: *food };
                let food = Step::Among(Part::Pick, vec![on]);
                Clicked::Answers(if self.purpose == Purpose::ForageCost {
                    Run::new(self.purpose, [food])
                } else {
                    self.way(SACRIFICE)
                        .over(Some(Run::new(Purpose::Sacrifice, [food])))
                })
            }
            (
                Stage::Browser(picked),
                Click::On {
                    on: Subject::Object { slot },
                },
            ) => {
                if let Some(at) = picked.iter().position(|&card| card == slot) {
                    picked.remove(at);
                } else if picked.len() < CARDS
                    && (self.graveyard.as_ref()).is_some_and(|(_, takes, _)| takes.contains(&slot))
                {
                    picked.push(slot);
                } else {
                    return Clicked::Same;
                }
                Clicked::Changed
            }
            (
                Stage::Browser(_),
                Click::Button {
                    button: ButtonId::Decline,
                },
            ) => {
                self.stage = Stage::Line(None);
                Clicked::Changed
            }
            (
                Stage::Browser(picked),
                Click::Button {
                    button: ButtonId::Confirm,
                },
            ) if picked.len() == CARDS => {
                let picked = std::mem::take(picked);
                Clicked::Answers(self.exiles(&picked))
            }
            _ => Clicked::Same,
        }
    }

    /// Whether Decline ends the whole question, as it does everywhere but in the browser, whose
    /// Cancel has that id.
    fn stage_declines(&self) -> bool {
        self.purpose == Purpose::Forage && !matches!(self.stage, Stage::Browser(_))
    }

    /// A press on the button at `index` of the costs: forage, then the others in order.
    fn choose_cost(&mut self, index: u16) -> Clicked {
        let Some(other) = usize::from(index).checked_sub(1) else {
            if self.foods.is_empty() && self.graveyard.is_none() {
                return Clicked::Same;
            }
            self.stage = Stage::Line(None);
            return Clicked::Changed;
        };
        (self.others.get(other)).map_or(Clicked::Same, |&(number, _)| {
            Clicked::Answers(self.way(number))
        })
    }

    /// The run that answers the question of which way with `number`.
    fn way(&self, number: u64) -> Run {
        Run::new(self.purpose, [Step::One(Part::Pick, Want::Number(number))])
    }

    /// The run that exiles `picked`, three cards of the graveyard.
    fn exiles(&self, picked: &[ObjectId]) -> Run {
        let picked: Vec<_> = picked
            .iter()
            .map(|&slot| Subject::Object { slot })
            .collect();
        let mut cards = (self.graveyard.as_ref())
            .map(|(_, _, pile)| pile.asked(&picked))
            .unwrap_or_default();
        // A mana ability's cost asks for the first card in the place of the way.
        let first = if self.purpose == Purpose::ForageCost {
            let first = cards.pop_front().into_iter().collect();
            Run::new(self.purpose, [Step::Among(Part::Pick, first)])
        } else {
            self.way(EXILE)
        };
        let rest = Run::new(Purpose::ExileCost, [Step::Upward(Part::Pick, cards)]);
        first.over(Some(rest))
    }

    pub fn show(&self, view: &mut PromptView) {
        let marked = |mark: Mark| {
            move |&slot: &ObjectId| Marked {
                on: Subject::Object { slot },
                mark,
            }
        };
        let end = || {
            self.end
                .iter()
                .map(|(id, words)| labelled(*id, words.clone(), true, false))
        };
        view.from = None;
        view.about = Vec::new();
        view.subtitle = Msg::default();
        view.marks = Vec::new();
        match &self.stage {
            Stage::Costs => {
                view.title = Msg::prompt_additional_cost_title();
                let forage = (!self.foods.is_empty() || self.graveyard.is_some())
                    .then(|| Msg::prompt_additional_cost_option("Forage"));
                view.buttons = (forage.into_iter().map(|words| (0, words)))
                    .chain((1u16..).zip(self.others.iter().map(|(_, words)| words.clone())))
                    .map(|(index, words)| labelled(ButtonId::Option { index }, words, true, false))
                    .chain(end())
                    .collect();
                view.body = ShapeBody::Mode {
                    about: Vec::new(),
                    selection: None,
                    displays: Vec::new(),
                    piles: Vec::new(),
                };
            }
            Stage::Line(picked) => {
                view.title = self.title.clone();
                view.marks = (self.foods.iter())
                    .map(|food| {
                        let selected = *picked == Some(*food);
                        marked(if selected {
                            Mark::Selected
                        } else {
                            Mark::Eligible
                        })(food)
                    })
                    .collect();
                // The pile's top card stands for the pile, which the client outlines on it.
                view.about = (self.graveyard.iter())
                    .filter_map(|(cards, ..)| cards.first().copied())
                    .collect();
                let opens = self.graveyard.as_ref().and_then(|_| zone_tab(GRAVEYARD, 0));
                view.buttons = (end())
                    .chain([confirm(
                        picked.map_or_else(|| submit(0), |_| Msg::prompt_forage_submit()),
                        picked.is_some(),
                    )])
                    .chain(opens.map(|words| labelled(OPEN_GRAVEYARD, words, true, false)))
                    .collect();
                view.body = pick_body(&[], 1, picked.as_slice(), Vec::new());
            }
            Stage::Browser(picked) => {
                let (cards, takes, _) = self.graveyard.as_ref().expect("a graveyard to browse");
                view.title = Msg::prompt_choose_title(3);
                view.subtitle = Msg::prompt_forage_browser();
                view.from = Some(GRAVEYARD);
                let full = picked.len() == CARDS;
                let blocked: Vec<ObjectId> = (cards.iter().copied())
                    .filter(|card| !takes.contains(card))
                    .collect();
                let eligible = (takes.iter()).filter(|card| !full && !picked.contains(card));
                view.marks = (picked.iter().map(marked(Mark::Selected)))
                    .chain(eligible.map(marked(Mark::Eligible)))
                    .chain(blocked.iter().map(marked(Mark::Blocked)))
                    .collect();
                view.buttons = vec![
                    confirm(submit(picked.len()), full),
                    labelled(ButtonId::Decline, self.cancel.clone(), true, false),
                ];
                view.body = pick_body(cards, 3, picked, blocked);
            }
        }
    }
}

/// The button that answers, put forward once what is picked is enough.
fn confirm(words: Msg, ready: bool) -> PromptButton {
    labelled(ButtonId::Confirm, words, ready, ready)
}

/// "Submit 2", the button of a pick with `picked` picked.
fn submit(picked: usize) -> Msg {
    counted(&Msg::prompt_submit(), picked, 3)
}

/// A pick of `needs` objects with `picked` picked, from `tray` or where they lie.
fn pick_body(
    tray: &[ObjectId],
    needs: u16,
    picked: &[ObjectId],
    blocked: Vec<ObjectId>,
) -> ShapeBody {
    ShapeBody::Pick {
        tray: tray.to_vec(),
        least: needs,
        most: needs,
        picked: picked
            .iter()
            .map(|&slot| Subject::Object { slot })
            .collect(),
        warned: Vec::new(),
        blocked,
        aim: None,
    }
}
