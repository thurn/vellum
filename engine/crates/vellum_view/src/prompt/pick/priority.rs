//! A priority as a prompt: a pick of what to play, cast or activate, with passing its button.

use vellum_card::definition::Shape;
use vellum_engine::card::{FaceIx, Purpose};
use vellum_engine::sorting;
use vellum_engine::{Layout, Scratch, SlotId as _, Zone, observe};
use vellum_messages::Msg;

use crate::prompt::held::{Clicked, Run, Step, Table, labelled};
use crate::prompt::mode::{Chosen, Mode, Offered, Way};
use crate::prompt::open::act_prompt;
use crate::prompt::wording::{PassLeads, omen_words, pass_words};
use crate::prompt::{
    ButtonId, ButtonKind, Click, Marked, PromptButton, PromptView, ShapeBody, TapPreview,
};
use crate::protocol::{
    Candidate, CandidateView, CastingCost, CastingName, DecisionView, ObjectView, PassTo, Side,
    hand_face, hand_face_down, own_activated,
};
use crate::protocol::{ObjectId, WayKeyword, evidence};
use crate::script::{Mark, Subject};

/// What the player may do with their priority, or at a halt, where passing is all.
#[derive(Clone, Debug)]
pub struct Priority {
    /// Each card a click uses, in the order the decision offers them, then the cards that
    /// stand for one of those.
    cards: Vec<Used>,
    /// The candidate that passes.
    pass: Option<u16>,
    /// The candidate that puts the revealed companion into hand.
    companion: Option<u16>,
    /// Whether the turn is the viewer's.
    yours: bool,
    /// Whether the turn after this one is the viewer's.
    next_yours: bool,
    /// The pass button's word where the view does not say where passing leads.
    word: Msg,
    buttons: Vec<PromptButton>,
    /// The priority's prompt as it opened, which the choice among a card's ways lies over.
    base: PromptView,
    /// The candidates' display information, by index.
    offered: Vec<Offered>,
    /// The choice open among the ways to use a card with several.
    acting: Option<Acting>,
}

/// The open choice among a card's ways, and the stand-in/offered pair if it stands for a twin.
#[derive(Clone, Debug)]
struct Acting {
    prompt: PromptView,
    mode: Mode,
    trade: Option<(ObjectId, ObjectId)>,
}

/// A card a click on uses, or the viewer's own life total.
#[derive(Clone, Debug)]
struct Used {
    on: Subject,
    /// What the engine offered for these ways (equal to `on` unless this card stands for an
    /// interchangeable twin).
    offered: Subject,
    /// The ways to use it, in the order the choice among them shows them.
    ways: Vec<Way>,
    /// Whether a way does more than tap it for mana
    /// ([CR 605.3a](https://yawgatog.com/resources/magic-rules/#R6053a): "A player may
    /// activate an activated mana ability whenever they have priority"): every untapped
    /// source can, which no mark need say.
    plays: bool,
    /// The permanents the payment a click on it makes taps: that of the first of its ways
    /// that pays mana, at its least X, in the engine's default plan.
    taps: Vec<ObjectId>,
    /// Whether the ways are to cast the card and to cast it as an Omen.
    omen: bool,
    /// The card's name, where a way is a special action and the choice shows the name over it.
    name: Msg,
}

/// What a click makes `option` happen on: a card, or for a payment that no card stands for,
/// the viewer's own life total. And whether it does more than make mana.
fn used<L: Layout>(table: &Table<'_, L>, option: &Candidate) -> Option<(Subject, bool)> {
    let card = |slot| Subject::Object { slot };
    let own_life = Subject::Player { player: Side::YOU };
    match *option {
        Candidate::PlayLand { slot, .. }
        | Candidate::Cast { slot, .. }
        | Candidate::Activate { slot, .. }
        | Candidate::TurnFaceUp { slot }
        | Candidate::PlotTop { slot }
        | Candidate::Unlock { slot, .. } => Some((card(slot), true)),
        // The player who started the effect can still end it after control of the
        // permanent changes. Use the offered effect's object, even across the table.
        Candidate::EndEffect { index } => {
            let on = table.shown.effects()[usize::from(index)]
                .affected
                .as_object();
            Some((on.map_or(own_life, |on| card(ObjectId::of(on.slot))), true))
        }
        Candidate::CancelDelayed { index } => {
            Some((delayed_card(table, index).map_or(own_life, card), true))
        }
        // Life is what the player pays.
        Candidate::PayLifeForMana { .. } => Some((own_life, true)),
        Candidate::Mana { slot, .. } => Some((card(slot), false)),
        _ => None,
    }
}

/// The card that stopping the delayed trigger at `index` is offered on: its source, wherever
/// that lies in sight, or else the object the trigger will act on. None where neither is
/// still there to click, as with a trigger about a player whose spell was shuffled away.
fn delayed_card<L: Layout>(table: &Table<'_, L>, index: u16) -> Option<ObjectId> {
    let delayed = table.shown.delayed().get(usize::from(index))?;
    let in_sight = |slot: L::Slot| {
        let public = matches!(
            table.shown.object(slot).zone(),
            Zone::Battlefield | Zone::Graveyard | Zone::Exile | Zone::Stack | Zone::Command
        );
        let id = ObjectId::of(slot);
        (public && table.view.objects.iter().any(|object| object.slot == id)).then_some(id)
    };
    // A spell that has resolved is a new object in the graveyard, so the source is known by
    // its card, which a copy of the spell or a reused slot doesn't share.
    let source = (delayed.of.source)
        .map(|source| source.slot)
        .filter(|&slot| table.shown.copiable(slot).record(table.t).0 == delayed.of.card)
        .and_then(in_sight);
    source.or_else(|| {
        (delayed.info.object)
            .filter(|&object| table.shown.is_current(object))
            .and_then(|object| in_sight(object.slot))
    })
}

/// The ways without a cast that pays the mana cost where a free cast of the same face,
/// options and card is offered whose payment would change nothing
/// ([`Candidate::Cast::pays_nothing_more`]), so a card whose only other way was that one is
/// used by a click with no choice, as Omniscience's free cast is.
fn without_redundant_payment(decision: &DecisionView, ways: &[Way]) -> Vec<Way> {
    let cast = |way: &Way| match *way {
        Way::Offered { index, .. } => match &decision.candidates[usize::from(index)].option {
            Candidate::Cast {
                slot,
                face,
                costs,
                casting_costs,
                pays_nothing_more,
                ..
            } => Some((*slot, *face, costs, casting_costs, *pays_nothing_more)),
            _ => None,
        },
        _ => None,
    };
    let free = |costs: &[CastingCost]| costs.iter().any(|c| c.kind == CastingName::WithoutPaying);
    ways.iter()
        .filter(|way| {
            let Some((slot, face, costs, casting, _)) = cast(way) else {
                return true;
            };
            free(casting)
                || !ways
                    .iter()
                    .filter_map(cast)
                    .any(|(s, f, c, other, settled)| {
                        settled && free(other) && s == slot && f == face && c == costs
                    })
        })
        .cloned()
        .collect()
}

impl Priority {
    pub(super) fn open<L: Layout>(table: &Table<'_, L>, decision: &DecisionView) -> Priority {
        let mut cards: Vec<Used> = Vec::new();
        let mut pass = None;
        let mut companion = None;
        for (i, candidate) in decision.candidates.iter().enumerate() {
            let i = u16::try_from(i).expect("at most 64 candidates");
            match candidate.option {
                Candidate::Pass => pass = Some(i),
                Candidate::Companion => companion = Some(i),
                _ => {}
            }
            let Some((on, plays)) = used(table, &candidate.option) else {
                continue;
            };
            let way = Way::Offered {
                index: i,
                level: None,
                keyword: WayKeyword::granted_in_hand(table.shown, table.t, &candidate.option),
            };
            match cards.iter_mut().find(|card| card.on == on) {
                Some(card) => {
                    card.ways.push(way);
                    card.plays |= plays;
                }
                None => cards.push(Used {
                    on,
                    offered: on,
                    ways: vec![way],
                    plays,
                    taps: Vec::new(),
                    omen: false,
                    name: Msg::default(),
                }),
            }
        }
        for card in &mut cards {
            card.ways = without_redundant_payment(decision, &card.ways);
            // A life total has no faces and pays with no permanent's mana.
            let Subject::Object { slot } = card.on else {
                continue;
            };
            card.ways = in_face_order(table, decision, slot, std::mem::take(&mut card.ways));
            card.ways = with_declined_gift(&decision.candidates, std::mem::take(&mut card.ways));
            card.ways = with_other_side(table, decision, slot, std::mem::take(&mut card.ways));
            card.omen = inset_first(table, decision, slot, &mut card.ways);
            card.taps = default_taps(decision, &card.ways);
            if card.ways.iter().any(Way::is_special_action) {
                card.name = (table.view.objects.iter())
                    .find(|object| object.slot == slot)
                    .and_then(|object| object.name.as_deref())
                    .map_or_default(Msg::literal);
            }
        }
        // Either of two interchangeable cards uses the one the engine offers for both.
        let offered: Vec<ObjectId> = cards.iter().filter_map(|card| slot_of(card.on)).collect();
        for (stand_in, offered) in table.stand_ins(&offered) {
            let offered = Subject::Object { slot: offered };
            let of = (cards.iter())
                .find(|card| card.on == offered)
                .expect("a card offered");
            cards.push(Used {
                on: Subject::Object { slot: stand_in },
                offered,
                ..of.clone()
            });
        }
        let mut priority = Priority {
            cards,
            pass,
            companion,
            yours: table.view.turn.active == Side::YOU,
            // A view that does not say has turns that alternate.
            next_yours: table
                .view
                .turn
                .next_active
                .map_or(table.view.turn.active != Side::YOU, |next| {
                    next == Side::YOU
                }),
            word: decision.prompt.words.decline.clone(),
            buttons: Vec::new(),
            base: (*decision.prompt).clone(),
            offered: offered_ways(table, decision),
            acting: None,
        };
        priority.reword(decision);
        priority
    }

    /// Words the buttons for `decision`: the pass, by where it leads, and the pass on to the
    /// viewer's next stop where passing would stop them again in this step.
    pub(super) fn reword(&mut self, decision: &DecisionView) {
        let leads = |to: &PassTo| match *to {
            PassTo::Resolve => PassLeads::Resolve,
            PassTo::CombatDamage => PassLeads::CombatDamage,
            PassTo::Step { step } => PassLeads::Step(step),
            PassTo::NextTurn => PassLeads::NextTurn,
        };
        let words = |leads| {
            let (label, caption) = pass_words(leads, self.yours, self.next_yours);
            (label, caption)
        };
        let (label, caption) = match (&decision.pass_to, decision.halt) {
            (_, true) => words(PassLeads::Halt),
            (Some(to), false) => words(leads(to)),
            (None, false) => (self.word.clone(), Msg::default()),
        };
        let pass = PromptButton {
            caption,
            ..labelled(ButtonId::Decline, label, self.pass.is_some(), true)
        };
        let on = (decision.pass_on.as_ref())
            .map(|to| labelled(ButtonId::PassOn, words(leads(to)).1, true, false));
        self.buttons = std::iter::once(pass).chain(on).collect();
    }

    pub(super) fn click(&mut self, click: Click) -> Clicked {
        let answers =
            |index: u16| Clicked::Answers(Run::new(Purpose::Priority, [Step::Index(index)]));
        // The choice among a card's ways takes every click while it is open.
        if let Some(acting) = &self.acting {
            return match acting.mode.click(click) {
                Chosen::Answers(run) => Clicked::Answers(match acting.trade {
                    Some((first, second)) => run.trading(first, second),
                    None => run,
                }),
                Chosen::Closes => {
                    self.acting = None;
                    Clicked::Changed
                }
                Chosen::Same => Clicked::Same,
            };
        }
        match click {
            Click::On { on } => match self.cards.iter().find(|card| card.on == on) {
                Some(Used {
                    on,
                    offered,
                    ways,
                    ..
                }) if let [ref only @ Way::Offered { index: way, .. }] = ways[..]
                    && !only.is_special_action()
                    && !self.offered[usize::from(way)].unlocks
                    && !self.offered[usize::from(way)].turns_face_up =>
                {
                    let run = Run::new(Purpose::Priority, [Step::Index(way)]);
                    Clicked::Answers(match trade(*on, *offered) {
                        Some((first, second)) => run.trading(first, second),
                        None => run,
                    })
                }
                // Several ways to use it, a door to unlock or a card to plot from the top of the
                // library: the choice opens over the priority.
                Some(card) => {
                    let slot = slot_of(on);
                    let mut prompt = act_prompt(slot);
                    if card.omen {
                        (prompt.title, prompt.subtitle) = omen_words();
                    }
                    let unlocks = |way: &Way| matches!(*way, Way::Offered { index, .. } if self.offered[usize::from(index)].unlocks);
                    if card.ways.iter().all(unlocks) {
                        // The buttons beside the Room say it all (Arena, `0f6xcsv1cA8 43:00`).
                        (prompt.title, prompt.subtitle) = (Msg::default(), Msg::default());
                    }
                    let mode = if let Some((asks, mode)) = slot.and_then(|slot| {
                        Mode::whether_to_behold_or_reveal(&self.offered, slot, &card.ways)
                    }) {
                        (prompt.title, prompt.subtitle) = (asks, Msg::default());
                        mode
                    } else {
                        Mode::act(
                            &self.offered,
                            (slot, &card.name),
                            &card.ways,
                            &prompt.words.cancel,
                        )
                    };
                    // A life total is no card the choice is about, so it is marked itself.
                    let mode = match on {
                        Subject::Player { player } => mode.counting(Some(player)),
                        _ => mode,
                    };
                    let trade = trade(card.on, card.offered);
                    self.acting = Some(Acting {
                        prompt,
                        mode,
                        trade,
                    });
                    Clicked::Changed
                }
                None => Clicked::Same,
            },
            Click::Button {
                button: ButtonId::Option { index },
            } if self.companion == Some(index) => answers(index),
            Click::Button {
                button: ButtonId::Decline,
            } => self.pass.map_or(Clicked::Same, answers),
            Click::Button {
                button: ButtonId::PassOn,
            } if self.buttons.iter().any(|b| b.id == ButtonId::PassOn) => Clicked::PassesOn,
            _ => Clicked::Same,
        }
    }

    /// What paying for each card `of` takes taps, for those whose payment taps anything.
    fn previews(&self, of: impl Fn(ObjectId) -> bool) -> Vec<TapPreview> {
        (self.cards.iter())
            .filter_map(|card| Some((slot_of(card.on)?, &card.taps)))
            .filter(|&(slot, taps)| of(slot) && !taps.is_empty())
            .map(|(card, taps)| TapPreview {
                card,
                taps: taps.clone(),
            })
            .collect()
    }

    /// Writes into `view` the state of the choice among a card's ways while it is open, and
    /// the priority's own otherwise: one prompt lies over the other, and they count their
    /// states as one.
    pub(super) fn show(&self, view: &mut PromptView) {
        let prompt = match &self.acting {
            Some(acting) => &acting.prompt,
            None => &self.base,
        };
        if view.purpose != prompt.purpose {
            *view = PromptView {
                revision: view.revision,
                ..prompt.clone()
            };
        }
        if let Some(acting) = &self.acting {
            // The card dropped stays outlined with what its first way taps while its ways are
            // chosen among, as Arena keeps the lands lit under its Choose One
            // (`iRr-GeSF0lI 21:26.0`).
            view.previews = self.previews(|slot| acting.prompt.about.contains(&slot));
            acting.mode.show(view);
            if view.buttons.iter().any(|b| b.kind == ButtonKind::Unlock) {
                // The Room and the lands that will pay glow while its button is open (Arena,
                // `0f6xcsv1cA8 43:00`).
                let room = (acting.prompt.about.iter()).map(|&slot| (slot, Mark::Selected));
                let lands = (view.previews.iter().flat_map(|preview| &preview.taps))
                    .map(|&slot| (slot, Mark::Suggested));
                view.marks = room
                    .chain(lands)
                    .map(|(slot, mark)| Marked {
                        on: Subject::Object { slot },
                        mark,
                    })
                    .collect();
            }
            return;
        }
        view.marks = (self.cards.iter())
            .filter(|card| card.plays)
            .map(|card| Marked {
                on: card.on,
                mark: Mark::Eligible,
            })
            .collect();
        view.unmarked_clicks = self
            .cards
            .iter()
            .filter(|card| !card.plays)
            .filter_map(|card| slot_of(card.on))
            .collect();
        view.previews = self.previews(|_| true);
        view.buttons.clone_from(&self.buttons);
        view.body = ShapeBody::Pick {
            tray: Vec::new(),
            least: 0,
            most: 1,
            picked: Vec::new(),
            warned: Vec::new(),
            blocked: Vec::new(),
            aim: None,
        };
    }
}

fn slot_of(on: Subject) -> Option<ObjectId> {
    match on {
        Subject::Object { slot } => Some(slot),
        _ => None,
    }
}

/// The cards that trade places in the answer where `on` stands for `offered`.
fn trade(on: Subject, offered: Subject) -> Option<(ObjectId, ObjectId)> {
    slot_of(on).zip(slot_of(offered)).filter(|(a, b)| a != b)
}

/// What the priority offers, each with the evidence it collects as its cost.
fn offered_ways<L: Layout>(table: &Table<'_, L>, decision: &DecisionView) -> Vec<Offered> {
    let offered = decision.candidates.iter();
    let Some(d) = table.d else {
        return offered.map(Offered::from).collect();
    };
    let mut scratch = Scratch::for_trial();
    let obs = observe(table.shown, table.t, &mut scratch, d.decider);
    offered
        .map(|way| Offered::from(way).collecting(evidence::of_way(table.t, obs, &way.option)))
        .collect()
}

/// Puts the ways that cast the Adventure or Omen of the card in `slot` before those that cast it
/// normally ([CR 721.3](https://yawgatog.com/resources/magic-rules/#R7213): "As a player casts an
/// omen card, the player chooses whether they cast the card normally or as an Omen"), which is
/// Arena's order (`SN9QFe2kM4Y` 42:44.0, `4_5h98ZoL50` 27:57.5). Whether the choice is between a
/// card and its Omen, which has words of its own.
fn inset_first<L: Layout>(
    table: &Table<'_, L>,
    decision: &DecisionView,
    slot: ObjectId,
    ways: &mut [Way],
) -> bool {
    let (Some(d), Some(object)) = (table.d, L::Slot::from_num(slot.0)) else {
        return false;
    };
    if ways.len() < 2 {
        return false;
    }
    let mut scratch = Scratch::for_trial();
    let obs = observe(table.shown, table.t, &mut scratch, d.decider);
    let shape = obs.card(object).map(|card| table.t.def(card).shape);
    if !matches!(shape, Some(Shape::Adventure | Shape::Omen)) {
        return false;
    }
    let face = |way: &Way| match *way {
        Way::Offered { index, .. } => match decision.candidates[usize::from(index)].option {
            Candidate::Cast { face, .. } => Some(face),
            _ => None,
        },
        Way::Unusable { .. } | Way::UnusableFace { .. } => None,
    };
    let casts = |ways: &[Way], ix: FaceIx| ways.iter().any(|way| face(way) == Some(ix.get()));
    let both = casts(ways, FaceIx::BACK) && casts(ways, FaceIx::FRONT);
    if both {
        sorting::by_key(ways, |way| face(way) != Some(FaceIx::BACK.get()));
    }
    both && shape == Some(Shape::Omen)
}

/// The ways of a spell that can be cast only with its gift promised, as where only the promise
/// gives it a legal target, after the face that promises none, dimmed: so a click opens the
/// choice, and the player sees that the cast promises a gift. Any other ways are as they were.
/// A spell that can be cast only without the promise has one way, and a click casts it.
fn with_declined_gift(candidates: &[CandidateView], mut ways: Vec<Way>) -> Vec<Way> {
    let cast = |way: &Way| match *way {
        Way::Offered { index, .. } => {
            let candidate = &candidates[usize::from(index)];
            match &candidate.option {
                Candidate::Cast {
                    face,
                    casting_costs,
                    ..
                } => {
                    let gives = (casting_costs.iter()).any(|c| c.kind == CastingName::Gift);
                    Some((*face, gives, candidate.label.clone()))
                }
                _ => None,
            }
        }
        Way::Unusable { .. } | Way::UnusableFace { .. } => None,
    };
    let promised = (ways.iter().enumerate())
        .find_map(|(at, way)| cast(way).filter(|(_, gives, _)| *gives).map(|c| (at, c)));
    if let Some((at, (face, _, label))) = promised
        && !(ways.iter().filter_map(cast)).any(|(other, gives, _)| other == face && !gives)
    {
        ways.insert(
            at,
            Way::UnusableFace {
                face,
                label,
                cost: None,
            },
        );
    }
    ways
}

/// The ways of a card in hand with morph, megamorph or disguise that can now be cast only face up,
/// or only face down, with the other of the two beside it, dimmed. Arena's chooser opens with both
/// even where one can't be paid for (`VBLoMG5n7uQ 23:23.5`), so a player who can only pay {3}
/// sees that the card goes face down, and one who can't sees the cast they are giving up. Any
/// other card's ways are as they were, except for the dimmed aftermath half in hand.
fn with_other_side<L: Layout>(
    table: &Table<'_, L>,
    decision: &DecisionView,
    slot: ObjectId,
    mut ways: Vec<Way>,
) -> Vec<Way> {
    let (Some(d), Some(object)) = (table.d, L::Slot::from_num(slot.0)) else {
        return ways;
    };
    // Whether the way casts the card face down, for one that casts it or plays it as a land.
    let sides = |way: &Way| match *way {
        Way::Offered { index, .. } => match &decision.candidates[usize::from(index)].option {
            Candidate::Cast { casting_costs, .. } => {
                Some(casting_costs.iter().any(|cost| cost.kind.is_face_down()))
            }
            Candidate::PlayLand { .. } => Some(false),
            _ => None,
        },
        Way::Unusable { .. } | Way::UnusableFace { .. } => None,
    };
    let (mut up, mut down) = (false, false);
    for side in ways.iter().filter_map(sides) {
        up |= !side;
        down |= side;
    }
    if up == down {
        return ways;
    }
    let mut scratch = Scratch::for_trial();
    let obs = observe(table.shown, table.t, &mut scratch, d.decider);
    if down {
        if let Some(front) = hand_face(table.t, obs, object) {
            let (face, label) = (front.face, front.label);
            ways.insert(
                0,
                Way::UnusableFace {
                    face,
                    label,
                    cost: None,
                },
            );
        }
    } else if let Some((back, cost)) = hand_face_down(table.t, obs, object) {
        let (face, label) = (back.face, back.label);
        ways.push(Way::UnusableFace {
            face,
            label,
            cost: Some(cost),
        });
    } else if obs.object(object).zone() == Zone::Hand
        && let Some(def) = obs.card(object).map(|card| table.t.def(card))
        && def.shape.is_split()
        && def.face(FaceIx::BACK).is_aftermath_half()
    {
        // Arena shows both halves before targeting (E5Hzcz9AWLk 11:46.5 and 31:38.5).
        // [CR 702.127a](https://yawgatog.com/resources/magic-rules/#R702127a): "This half of
        // this split card can't be cast from any zone other than a graveyard".
        ways.push(Way::UnusableFace {
            face: FaceIx::BACK.get(),
            label: Msg::prompt_candidate_cast(def.face_name(FaceIx::BACK)),
            cost: None,
        });
    }
    ways
}

/// The permanents that paying for a card with `ways` taps, by the engine's default plan at the
/// least X. A card with one way is cast or played by a click. A card with several opens the
/// choice among them, and its first way that taps anything stands for them: Arena outlines
/// the lands of the default way while that choice is still to come (`iRr-GeSF0lI 21:25.25`).
///
/// A Room's click opens the buttons of the doors it can unlock beside each other, so the lands of
/// every one of them stand for the Room.
fn default_taps(decision: &DecisionView, ways: &[Way]) -> Vec<ObjectId> {
    let mut plans = (ways.iter())
        .filter_map(|way| match *way {
            Way::Offered { index: i, .. } => Some(&decision.candidates[usize::from(i)]),
            Way::Unusable { .. } | Way::UnusableFace { .. } => None,
        })
        .filter_map(|candidate| candidate.payments.iter().min_by_key(|p| p.x.unwrap_or(0)))
        .map(|payment| payment.taps.clone())
        .filter(|taps| !taps.is_empty());
    let mut taps = plans.next().unwrap_or_default();
    let unlocks = |way: &Way| {
        matches!(*way, Way::Offered { index, .. }
            if matches!(decision.candidates[usize::from(index)].option, Candidate::Unlock { .. }))
    };
    if ways.iter().all(unlocks) {
        for land in plans.flatten() {
            if !taps.contains(&land) {
                taps.push(land);
            }
        }
    }
    taps
}

/// The ways to use the card in `slot` that the priority `decision` offers, `offered`, as the
/// choice among them shows them. A card in hand with a hand-activated ability (such as cycling
/// or channel) always shows its cast or land face beside its hand-activated abilities, dimming
/// whichever is unavailable now (`9-iWvWANENU 42:50.37–42:50.90`, `3sEoP_s4DQE 28:16.00`,
/// `5UHzpVvUkfI 42:18.75`, `bJQDi6NIrZA 26:12.50`). A permanent with two or more activated
/// abilities that are not mana abilities shows each of those in the order its face lists them,
/// those it cannot activate now among them, and then its other ways: Arena's "Choose One" for
/// a planeswalker has a frame for every loyalty ability, one its loyalty cannot pay dimmed
/// (`2VW6ZzmS8U4 6:24.5`), so that a click on such a permanent always opens the choice. Any
/// other card shows what is offered.
fn in_face_order<L: Layout>(
    table: &Table<'_, L>,
    decision: &DecisionView,
    slot: ObjectId,
    offered: Vec<Way>,
) -> Vec<Way> {
    let activates = |way: &Way, ability: u8| match *way {
        Way::Offered { index: i, .. } => {
            decision.candidates[usize::from(i)].option
                == Candidate::Activate {
                    slot,
                    ability,
                    granted: false,
                    merged: None,
                }
        }
        Way::Unusable { .. } | Way::UnusableFace { .. } => false,
    };
    let is_play_or_cast = |way: &Way| match *way {
        Way::Offered { index: i, .. } => matches!(
            decision.candidates[usize::from(i)].option,
            Candidate::Cast { .. } | Candidate::PlayLand { .. }
        ),
        Way::Unusable { .. } | Way::UnusableFace { .. } => false,
    };
    let own = |way: &Way| match *way {
        Way::Offered { index: i, .. } => matches!(
            decision.candidates[usize::from(i)].option,
            Candidate::Activate {
                granted: false,
                merged: None,
                ..
            }
        ),
        Way::Unusable { .. } | Way::UnusableFace { .. } => false,
    };
    let (Some(d), Some(object)) = (table.d, L::Slot::from_num(slot.0)) else {
        return offered;
    };
    let mut scratch = Scratch::for_trial();
    let obs = observe(table.shown, table.t, &mut scratch, d.decider);
    if obs.object(object).zone() == Zone::Library {
        return plotting_from_library(decision, offered);
    }
    let mut abilities = own_activated(table.t, obs, object);
    // A Class's past levels leave the choices. At level 2, clicking the Class
    // activates its only remaining level directly (3sEoP_s4DQE 26:32).
    if let Some(current) = table
        .view
        .objects
        .iter()
        .find(|card| card.slot == slot)
        .and_then(ObjectView::class_level)
    {
        abilities.retain(|ability| ability.level.is_none_or(|level| level > current));
    }
    // Keep the cast face beside a granted special action even when only the action is
    // affordable. A granted action has no entry among the card's printed abilities.
    let primary = hand_face(table.t, obs, object)
        .filter(|_| !abilities.is_empty() || offered.iter().any(Way::is_special_action));
    if primary.is_none() && (!offered.iter().any(own) || abilities.len() < 2) {
        return offered;
    }
    let has_primary = primary.is_some();
    let mut ways = Vec::with_capacity(usize::from(has_primary) + abilities.len() + offered.len());
    if let Some(primary) = primary {
        if offered.iter().any(is_play_or_cast) {
            ways.extend(offered.iter().filter(|way| is_play_or_cast(way)).cloned());
        } else {
            ways.push(Way::UnusableFace {
                face: primary.face,
                label: primary.label,
                cost: None,
            });
        }
    }
    for ability in &abilities {
        let before = ways.len();
        ways.extend(offered.iter().filter_map(|way| match *way {
            Way::Offered { index, .. } if activates(way, ability.ability) => Some(Way::Offered {
                index,
                level: ability.level,
                keyword: ability.keyword,
            }),
            _ => None,
        }));
        if ways.len() == before {
            ways.push(Way::Unusable {
                nth: ability.nth,
                label: ability.label.clone(),
                level: ability.level,
                keyword: ability.keyword,
                evidence: evidence::of_way(
                    table.t,
                    obs,
                    &Candidate::Activate {
                        slot,
                        ability: ability.ability,
                        granted: false,
                        merged: None,
                    },
                ),
            });
        }
    }
    let shown = |way: &Way| {
        (has_primary && is_play_or_cast(way)) || abilities.iter().any(|a| activates(way, a.ability))
    };
    ways.extend(offered.into_iter().filter(|way| !shown(way)));
    ways
}

/// The ways to use the top card of the library, where the only ability one can take is plot, the
/// card's own or the one an effect gives it: each is captioned as plotting a card from a hand is.
fn plotting_from_library(decision: &DecisionView, mut ways: Vec<Way>) -> Vec<Way> {
    for way in &mut ways {
        if let Way::Offered { index, keyword, .. } = way
            && matches!(
                decision.candidates[usize::from(*index)].option,
                Candidate::Activate { .. } | Candidate::PlotTop { .. }
            )
        {
            *keyword = Some(WayKeyword::Plot);
        }
    }
    ways
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cast of the card in slot 1, with its gift promised if `gives`.
    fn cast(gives: bool) -> CandidateView {
        let gift = CastingCost {
            kind: CastingName::Gift,
            mana: "a card".to_owned(),
        };
        CandidateView {
            label: Msg::literal("Cast"),
            option: Candidate::Cast {
                slot: ObjectId(1),
                face: 0,
                costs: Vec::new(),
                casting_costs: gives.then_some(gift).into_iter().collect(),
                total_mana: None,
                pays_nothing_more: false,
            },
            payments: Vec::new(),
            blocks: Vec::new(),
            nth: None,
            text: None,
            targets: Vec::new(),
        }
    }

    /// The ways of the card where `candidates` are all its casts: for each, whether it can be
    /// chosen.
    fn choosable(candidates: &[CandidateView]) -> Vec<bool> {
        let offered = (0..candidates.len())
            .map(|index| Way::Offered {
                index: u16::try_from(index).unwrap(),
                level: None,
                keyword: None,
            })
            .collect();
        (with_declined_gift(candidates, offered).iter())
            .map(|way| matches!(way, Way::Offered { .. }))
            .collect()
    }

    /// Long River's Pull may target a noncreature spell only if its gift is promised, so with
    /// no creature spell to counter its cast without the gift is shown dimmed.
    #[test]
    fn a_spell_castable_only_with_its_gift_shows_the_other_cast_dimmed() {
        assert_eq!(choosable(&[cast(true)]), [false, true]);
        assert_eq!(choosable(&[cast(false)]), [true]);
        assert_eq!(choosable(&[cast(false), cast(true)]), [true, true]);
    }
}
