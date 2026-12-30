//! The pick shape: objects picked one click at a time, where they lie or from a tray.
//!
//! A priority is a pick of what to use ([`Priority`]). A choice of targets, an untap of lands,
//! a choice among permanents and a choice of cards from a hand, a library or a graveyard
//! (`zone.rs`) are picks of objects ([`Objects`]): each click picks or unpicks one, and the
//! prompt answers by a button, or by the click itself where one object on the table is all it
//! takes. A division of combat damage is a pick of the blockers that die ([`Damage`]).

mod costs;
mod damage;
pub(super) mod departed;
mod evidence;
mod labels;
mod limits;
pub(super) mod materials;
mod offered;
mod owners;
mod priority;
mod sight;
mod tabs;
mod target_words;
mod together;
mod types;
mod untap;
mod zone;

use sight::lie_in_sight;
use vellum_engine::card::{Part, Purpose, Types};
use vellum_engine::{Layout, SlotId as _, target_takes};
use vellum_messages::Msg;

use self::damage::Damage;
use self::offered::{offered_targets, with_stand_ins};
use self::priority::Priority;
use self::tabs::Tabs;
pub(super) use self::zone::Pile;
use self::zone::target_tray;
use super::held::{Clicked, Run, Step, Table, Want, labelled};
use super::{ButtonId, Click, Lies, Marked, PartName, PromptButton, PromptView, ShapeBody};
use crate::protocol::ObjectId;
use crate::protocol::{Candidate, DecisionView, ObjectView, Side, ZoneName};
use crate::script::{Arrow, Mark, Subject};

/// The state of a prompt of the pick shape.
#[derive(Clone, Debug)]
pub enum Pick {
    Priority(Box<Priority>),
    Objects(Box<Objects>),
    Damage(Damage),
}

impl Pick {
    /// The state the prompt for `purpose` of `decision`, the open decision on `table`, opens
    /// in, if it is a pick whose state the session holds.
    pub fn open<L: Layout>(
        table: &Table<'_, L>,
        purpose: Purpose,
        decision: &DecisionView,
    ) -> Option<Pick> {
        let prompt = &decision.prompt;
        // Priority, combat damage and targets have their own forms. Other picks depend
        // on where the choices lie, on the table or in a tray.
        let hidden = matches!(
            prompt.from.map(|lies| lies.zone),
            Some(ZoneName::Hand | ZoneName::Library)
        );
        let from_zone = || {
            Objects::from_zone(table, purpose, decision)
                .map(Box::new)
                .map(Pick::Objects)
        };
        match (purpose, prompt.part) {
            (Purpose::Priority, _) => {
                Some(Pick::Priority(Box::new(Priority::open(table, decision))))
            }
            (Purpose::CombatDamage, _) => Damage::open(table, decision).map(Pick::Damage),
            // An ability on the stack is named on the table by a number the script gives it,
            // which this state has no way to learn: a choice that offers one is answered by
            // the candidates' buttons.
            (
                Purpose::Target
                | Purpose::Retarget
                | Purpose::ChangeTarget
                | Purpose::CopyOrder
                | Purpose::Choose,
                PartName::Count | PartName::Pick,
            ) if (decision.candidates.iter())
                .any(|c| matches!(c.option, Candidate::Ability { .. })) =>
            {
                None
            }
            (
                Purpose::Target | Purpose::Retarget | Purpose::ChangeTarget,
                PartName::Count | PartName::Pick,
            ) => Some(Pick::Objects(Box::new(Objects::targets(table, decision)))),
            (Purpose::Target | Purpose::Retarget | Purpose::ChangeTarget, _) => None,
            // Both zones share one pick even when the first or only candidate is in hand.
            // The table pick keeps Cancel available while the caster chooses what to behold.
            (Purpose::SacrificeOrDiscard | Purpose::Behold, PartName::Pick) => Some(Pick::Objects(
                Box::new(Objects::on_table(table, purpose, decision)),
            )),
            // The same avatars as targets, but the player can change their choice before
            // Submit 1 (jD7VqaT8VC8 16:33.25, RwKoGGUmw2k 32:17.67). This is not targeting.
            (Purpose::ChoosePlayer, _) => {
                let mut players = Objects::targets(table, decision);
                players.confirmed = true;
                // An additional vote for a player may be declined: Submit 0.
                players.ends = (decision.candidates.iter()).any(|c| c.option == Candidate::Done);
                if players.ends {
                    players.least = 0;
                }
                players.friendly = None;
                players.aim = None;
                Some(Pick::Objects(Box::new(players)))
            }
            // The players who can help to pay, chosen as a chosen player is. Nobody is Decline.
            (Purpose::AssistHelper, _) => {
                let mut players = Objects::targets(table, decision);
                players.confirmed = true;
                players.ends = (decision.candidates.iter()).any(|c| c.option == Candidate::Done);
                players.friendly = None;
                players.aim = None;
                Some(Pick::Objects(Box::new(players)))
            }
            // A yes or no before a pick of permanents is the pick, picked where they lie, as
            // Arena's "Sacrifice a creature?" over Decline and Submit 0 (`XYkigNjhINU 33:11.0`).
            (_, PartName::Whether)
                if prompt.from.map(|lies| lies.zone) == Some(ZoneName::Battlefield) =>
            {
                Some(Pick::Objects(Box::new(Objects::on_table(
                    table, purpose, decision,
                ))))
            }
            // "Exile one or more other artifacts you control with total mana value 3": permanents,
            // each picked where it lies. So are craft's materials (`materials.rs`).
            (Purpose::ExileCost, PartName::Pick)
                if limits::exact(table).is_some() || materials::asked(table) =>
            {
                Some(Pick::Objects(Box::new(Objects::on_table(
                    table, purpose, decision,
                ))))
            }
            // "As this enters, you may exile two creature cards from graveyards": the prompt lies
            // with the card that asks, on the stack, and the cards may be buried in any graveyard.
            (Purpose::ExileCost, PartName::Pick)
                if sight::buried_in_graveyards(table, decision) =>
            {
                Some(Pick::Objects(Box::new(Objects::on_table(
                    table, purpose, decision,
                ))))
            }
            // A yes or no before the picks, and cards of a hand or a library: looked over
            // in a tray or in hand (`zone.rs`). A cost's cards are too, whose graveyard the engine
            // takes them from in its own order.
            (_, PartName::Whether | PartName::Instead)
            | (Purpose::ExileCost | Purpose::ExileOtherCost | Purpose::Delve, _) => from_zone(),
            // Each off-table button answers immediately. A pick of several cards needs
            // the ordinary tray so the player can select them together before submitting.
            (_, PartName::Pick)
                if table.record.most <= 1 && departed::offered(purpose, decision) =>
            {
                Some(Pick::Objects(Box::new(Objects::sources(table, decision))))
            }
            (_, PartName::Pick) if hidden => from_zone(),
            (_, PartName::Pick) => Some(Pick::Objects(Box::new(Objects::on_table(
                table, purpose, decision,
            )))),
            _ => None,
        }
    }

    pub fn click(&mut self, click: Click) -> Clicked {
        match self {
            Pick::Priority(priority) => priority.click(click),
            Pick::Objects(objects) => objects.click(click),
            Pick::Damage(damage) => damage.click(click),
        }
    }

    pub fn reword(&mut self, decision: &DecisionView) {
        if let Pick::Priority(priority) = self {
            priority.reword(decision);
        }
    }

    /// Writes the state into `view`: its marks, its buttons and the shape's own.
    pub fn show(&self, view: &mut PromptView) {
        match self {
            Pick::Priority(priority) => priority.show(view),
            Pick::Objects(objects) => objects.show(view),
            Pick::Damage(damage) => damage.show(view),
        }
    }
}

/// A pick of objects: targets, or cards and permanents chosen for an effect.
#[derive(Clone, Debug)]
pub struct Objects {
    purpose: Purpose,
    /// What the prompt asks as it opened.
    title: Msg,
    /// What a click can pick: what the decision offers, in its order, then the cards that
    /// stand for one of those ([`Table::stand_ins`]).
    eligible: Vec<Subject>,
    /// The cards laid out to pick from; empty when they are picked where they lie.
    tray: Vec<ObjectId>,
    /// The tabs of a browser that shows one zone at a time, with the one shown: targets in
    /// either player's graveyard, or cards from two zones of the player who chooses.
    tabs: Option<Tabs>,
    /// The tray's cards by the player whose each is, where the prompt says (`owners`).
    owners: Vec<super::TrayGroup>,
    /// The card types of each pick in a choice that takes one card of each type.
    type_picks: Vec<(ObjectId, Types)>,
    /// The number of card types a graveyard cost requires, if it counts types.
    types_need: Option<u8>,
    evidence: Option<evidence::Evidence>,
    limit: limits::Limit,
    /// For targets compared with each other: what they may be together.
    together: Option<together::Together>,
    least: u16,
    most: u16,
    picked: Vec<Subject>,
    /// What the run opens with, before its picks.
    opens: Opens,
    /// The decision offers an end to the picks, which the run ends with.
    ends: bool,
    /// The prompt accepts its button rather than a single click on a card.
    confirmed: bool,
    /// The cards lie in a pile the engine takes them from in order (`zone.rs`).
    pile: Option<zone::Pile>,
    /// For targets: those the viewer controls, which a pick marks as theirs.
    friendly: Option<Vec<Subject>>,
    /// For targets: the tone of the live targeting arrow (`HostileTarget` for harmful effects,
    /// `FriendlyTarget` for beneficial effects, `None` for neutral/unknown).
    aim: Option<Arrow>,
    /// Those the prompt asks about before it answers with them, each with its question.
    warned: Vec<(Subject, Msg)>,
    /// Those of `warned` whose question is ward's, which explains itself in the subtitle.
    ward_targets: Vec<Subject>,
    /// The pick waits for the prompt's button, which confirms it: what the prompt says of
    /// each while it is the one picked. Empty where a click on one answers.
    aimed: Vec<(Subject, Msg)>,
    /// The buttons' words, with the number picked and the number it takes still to add
    /// ([`super::wording::counted`]).
    confirm: Msg,
    several: Msg,
    decline: Msg,
    /// The caption for taking back this cast, when the session can still do so.
    cancel: Option<Msg>,
    /// Triggered "you may ... target ..." ability: Decline picks a legal target to put the
    /// ability on the stack and records `No` for its resolution `May`.
    may_target: bool,
    /// The buttons of the candidates with no card to click (`departed.rs`).
    elsewhere: Vec<PromptButton>,
}

/// What a pick's run opens with, before the picks of its objects.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Opens {
    /// Nothing: the picks are all there is.
    Picks,
    /// The number picked: a count of targets
    /// ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c): "If the spell has a
    /// variable number of targets, the player announces how many targets they will choose
    /// before they announce those targets").
    Count,
    /// Whether to pick at all: yes with something picked, no with nothing.
    Whether,
    /// Whether to answer with one of these alone in place of the picks the prompt takes: yes
    /// with one of them picked and nothing else, no otherwise
    /// ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812): "Some spells,
    /// activated abilities, and triggered abilities read, '[Do something]. If [a player]
    /// [does, doesn't, or can't], [effect].' Or '[A player] may [do something]. If [that
    /// player] [does, doesn't, or can't], [effect].'").
    Instead(Vec<Subject>),
}

fn card(slot: ObjectId) -> Subject {
    Subject::Object { slot }
}

fn object(view: &[ObjectView], slot: ObjectId) -> Option<&ObjectView> {
    view.iter().find(|o| o.slot == slot)
}

impl Objects {
    /// A choice of targets, opening at its count or at its first target. A count is taken
    /// with the targets: the player picks them and the run announces how many.
    fn targets<L: Layout>(table: &Table<'_, L>, decision: &DecisionView) -> Objects {
        let prompt = &decision.prompt;
        let counted = prompt.part == PartName::Count;
        let (mut eligible, counts) = offered_targets(decision);
        let together = together::Together::open(table, &eligible);
        let retarget = prompt.purpose == Purpose::Retarget;
        with_stand_ins(table, &mut eligible);
        let all = u16::try_from(eligible.len()).unwrap_or(u16::MAX);
        let (least, most) = if counted {
            let (lo, hi) = (counts.iter().min(), counts.iter().max());
            let most = u16::from(hi.copied().unwrap_or(0)).min(all);
            (u16::from(lo.copied().unwrap_or(0)).min(most), most)
        } else {
            let most = table.record.most.max(1).min(all);
            (most, most)
        };
        let objects = &table.view.objects;
        let of = |on: Subject| match on {
            Subject::Object { slot } => object(objects, slot),
            _ => None,
        };
        let yours = |on: &Subject| match *on {
            Subject::Player { player } => player == Side::YOU,
            on => of(on).is_some_and(|o| o.controller == Side::YOU),
        };
        // What the prompt says of `on` in the words `words` gives for its name.
        let says = |on: Subject, words: fn(Option<&str>) -> Msg| {
            (on, words(of(on).and_then(|o| o.name.as_deref())))
        };
        let friendly: Vec<Subject> = eligible.iter().copied().filter(yours).collect();
        // UI Conventions, exception 7: a removal aimed at the viewer's own permanent, or a
        // counter at their own spell, is asked about first. The engine says whether the
        // effect whose target is being chosen would take the object.
        let taken = |on: &Subject| match *on {
            Subject::Object { slot } => L::Slot::from_num(slot.0)
                .is_some_and(|slot| target_takes(table.shown, table.t, slot)),
            _ => false,
        };
        let ward_targets = target_words::ward_targets(table, &eligible, &friendly);
        let warned = (friendly.iter().copied())
            .filter(taken)
            .map(|on| says(on, target_words::own_target))
            .chain(
                ward_targets
                    .iter()
                    .map(|&on| (on, Msg::prompt_ward_warning_title())),
            )
            .collect();
        // Among two or more spells on the stack, the pick waits for the button, as in Arena's
        // browser of the stack, and none opens picked (UI Conventions, "Targeting a spell"):
        // a click on a spell picks it, and one on another takes its place.
        let spell = |&on: &Subject| of(on).is_some_and(|o| o.zone == ZoneName::Stack);
        let browsed = !counted && most == 1 && eligible.len() > 1 && eligible.iter().all(spell);
        let aimed: Vec<_> = (eligible.iter().copied())
            .filter(|_| browsed)
            .map(|on| says(on, target_words::aimed))
            .collect();
        let title = if retarget
            && eligible
                .iter()
                .all(|on| matches!(on, Subject::Player { .. }))
        {
            Msg::prompt_retarget_player()
        } else if browsed {
            target_words::aimed(None)
        } else {
            prompt.title.clone()
        };
        let mut tray = target_tray(&eligible, objects);
        let owners = owners::ante(table, &mut tray);
        let tabs = (tray.len() == eligible.len())
            .then(|| Tabs::graveyards(table, &tray))
            .flatten();
        // A target chosen while casting or activating offers Cancel, as Arena's target prompt
        // does beside Submit 0 ("Target a creature.", `0VsYGs88NXA 25:33.5`).
        let may_target = target_words::may_target(table, counted, retarget, least, most);
        Objects {
            purpose: prompt.purpose,
            title,
            limit: limits::Limit::targets(table, counted, &eligible),
            eligible,
            tray,
            tabs,
            owners,
            type_picks: Vec::new(),
            types_need: None,
            evidence: None,
            together,
            least,
            most,
            picked: Vec::new(),
            opens: if counted { Opens::Count } else { Opens::Picks },
            ends: false,
            confirmed: false,
            pile: None,
            friendly: Some(friendly),
            aim: target_words::aim_arrow(table),
            warned,
            ward_targets,
            aimed,
            confirm: prompt.words.confirm.clone(),
            several: prompt.words.counted.clone(),
            cancel: decision.cancellable.then(|| prompt.words.cancel.clone()),
            decline: target_words::decline(may_target, &prompt.words.decline),
            may_target,
            elsewhere: Vec::new(),
        }
    }

    /// A choice among cards and permanents for an effect or a rule: an untap of lands, the
    /// legend to keep, a card. Permanents and spells are picked where they lie, as Arena picks
    /// the lands of an untap on the battlefield however many there are. Cards in any other zone
    /// — a graveyard, exile, a hand or a library — are laid out in a tray so every eligible
    /// card is shown prominently, as Arena's "Choose One" browser shows cards exiled with
    /// Currency Converter (`WCknTZNbraE 53:53.0`, `5UHzpVvUkfI 25:17.0`, `3sEoP_s4DQE 27:06.0`).
    fn on_table<L: Layout>(
        table: &Table<'_, L>,
        purpose: Purpose,
        decision: &DecisionView,
    ) -> Objects {
        let prompt = &decision.prompt;
        let whether = prompt.part == PartName::Whether;
        let (offered, eligible) = offered::on_table(table, decision, whether);
        let (at_least, ends) = limits::ends(table, purpose, decision);
        let mut tray = if lie_in_sight(table, purpose, &offered) {
            Vec::new()
        } else {
            eligible
                .iter()
                .filter_map(|&on| match on {
                    Subject::Object { slot } => Some(slot),
                    _ => None,
                })
                .collect()
        };
        let owners = if purpose == Purpose::Process {
            owners::exiled(table, &mut tray)
        } else {
            Vec::new()
        };
        let tabs = matches!(purpose, Purpose::EnterAsCopy | Purpose::ExileCost)
            .then(|| Tabs::both_graveyards(table, &tray, (prompt.title.clone(), Msg::default())))
            .flatten();
        let limit = limits::Limit::open(table, &eligible);
        let any_number = matches!(limit, limits::Limit::AnyNumber);
        let all = u16::try_from(limit.picks(&eligible)).unwrap_or(u16::MAX);
        // Proliferate offers one holder at a time until Done. The player chooses
        // "any number of permanents and/or players" in one prompt (CR 701.34a). Time travel does
        // the same (CR 701.56a).
        let most = match purpose {
            Purpose::Proliferate | Purpose::TimeTravel => all,
            _ => table.record.most.max(1).min(all),
        };
        let picked = if purpose == Purpose::Untap {
            untap::opening(table, &eligible, usize::from(most))
        } else {
            Vec::new()
        };
        Objects {
            purpose,
            title: prompt.title.clone(),
            limit,
            eligible,
            tray,
            tabs,
            owners,
            type_picks: Vec::new(),
            types_need: None,
            evidence: None,
            together: None,
            least: match at_least {
                Some(least) => least.min(most),
                None if ends || whether => 0,
                None => most,
            },
            most,
            picked,
            opens: if whether {
                Opens::Whether
            } else {
                Opens::Picks
            },
            ends,
            confirmed: any_number || costs::waits_for_button(purpose, decision.cancellable),
            pile: None,
            friendly: None,
            aim: None,
            warned: Vec::new(),
            ward_targets: Vec::new(),
            aimed: Vec::new(),
            confirm: prompt.words.confirm.clone(),
            several: prompt.words.counted.clone(),
            decline: prompt.words.decline.clone(),
            cancel: ((any_number || costs::may_cancel(purpose)) && decision.cancellable)
                .then(|| prompt.words.cancel.clone()),
            may_target: false,
            elsewhere: Vec::new(),
        }
    }

    /// A single target answers wherever it lies. Manifest dread also answers in the tray:
    /// Arena offers both cards without a Submit button (`0f6xcsv1cA8 16:41.5` and `19:42`).
    /// Other picks in a tray or a hand wait for confirmation.
    fn answers_by_click(&self) -> bool {
        let direct = (self.tray.is_empty() && !self.confirmed)
            || self.friendly.is_some()
            || self.purpose == Purpose::ManifestDread;
        self.most == 1
            && direct
            && !self.ends
            && self.aimed.is_empty()
            && self.purpose != Purpose::Retarget
    }

    /// Whether one of the cards the prompt takes alone in place of its picks is all that is
    /// picked.
    fn alone(&self) -> bool {
        match (&self.opens, &self.picked[..]) {
            (Opens::Instead(about), [one]) => about.contains(one),
            _ => false,
        }
    }

    /// What `of` says of the one object picked, if it says anything of it.
    fn says<'a>(&self, of: &'a [(Subject, Msg)]) -> Option<&'a Msg> {
        let picked = self.picked.first()?;
        let (_, says) = of.iter().find(|(on, _)| on == picked)?;
        Some(says)
    }

    /// The question the prompt is asking about its pick, if it is: the pick is one it asks
    /// about before a click answers with it.
    fn asking(&self) -> Option<&Msg> {
        self.says(&self.warned).filter(|_| self.answers_by_click())
    }

    /// Whether the prompt may answer with nothing: no target, no pick where the decision
    /// offers an end, or a no to whether to pick at all.
    fn declines(&self) -> bool {
        if self.limit.total(&self.picked).is_some() {
            return false;
        }
        match self.opens {
            Opens::Whether => true,
            Opens::Count => self.ends || self.least == 0,
            // A cost of one or more ends only once it has its least.
            Opens::Picks | Opens::Instead(_) => {
                (self.ends
                    && (!matches!(
                        self.purpose,
                        Purpose::Sacrifice | Purpose::ExileCost | Purpose::Delve
                    ) || self.least == 0))
                    || self.may_target
                    || self.purpose == Purpose::Retarget
            }
        }
    }

    /// Whether what is picked answers the prompt.
    fn ready(&self) -> bool {
        if let Some((total, limit)) = self.limit.power(&self.picked) {
            return total <= limit;
        }
        if let Some((have, need)) = self.limit.least_power(&self.picked) {
            return have >= need && !self.picked.is_empty();
        }
        if let Some(ready) = self.limit.makes_total(&self.picked) {
            return ready;
        }
        if let Some(evidence) = &self.evidence {
            return (self.picked.is_empty() && self.ends) || evidence.ready(&self.picked);
        }
        if let Some(need) = self.types_need {
            return self.types_among(None).0.count_ones() >= u32::from(need);
        }
        let picked = self.picked.len();
        // Permanents an effect offers to tap or sacrifice are all paid or none: fewer pay
        // nothing.
        if matches!(
            self.purpose,
            Purpose::TapCost | Purpose::TapX | Purpose::MaySacrifice
        ) && !matches!(self.limit, limits::Limit::AnyNumber)
            && picked != usize::from(self.most)
        {
            return false;
        }
        // Several cards or permanents that an effect lets a player give up are one cost too.
        if matches!(self.purpose, Purpose::Discard | Purpose::Sacrifice)
            && matches!(self.opens, Opens::Whether)
            && picked > 0
            && picked != usize::from(self.most)
        {
            return false;
        }
        // An optional discard offers both Submit 0 and Decline.
        let optional_discard = self.purpose == Purpose::Discard && self.ends;
        let enough = (usize::from(self.least)..=usize::from(self.most)).contains(&picked)
            && (picked > 0
                || !self.declines()
                || self.submits_none()
                || optional_discard
                || self.purpose.takes_by_type());
        enough || self.alone()
    }

    fn pick(&mut self, on: Subject) -> Clicked {
        if !self.eligible.contains(&on)
            || (self.tabs.as_ref()).is_some_and(|tabs| tabs.picks_shown_only() && !tabs.shows(on))
        {
            return Clicked::Same;
        }
        let full = self.picked.len() >= usize::from(self.most);
        if !full && self.picked.contains(&on) && self.limit.again(&self.picked, on) {
            self.picked.push(on);
            return Clicked::Changed;
        }
        if let Some(at) = self.picked.iter().position(|&p| p == on) {
            self.picked.remove(at);
            return Clicked::Changed;
        }
        if self.limit.blocked(&self.picked).any(|id| card(id) == on)
            || self.ruled_out(on)
            || self.blocked_by_types().any(|slot| card(slot) == on)
            || self
                .evidence
                .as_ref()
                .is_some_and(|evidence| !evidence.can_add(&self.picked, on))
        {
            return Clicked::Same;
        }
        if self.purpose.takes_by_type()
            && self
                .blocked_by_picks(self.matched_types())
                .any(|slot| card(slot) == on)
        {
            return Clicked::Same;
        }
        if self.most == 1 {
            // Another pick takes the place of the one made.
            self.picked = vec![on];
            return if self.answers_by_click() && self.asking().is_none() {
                Clicked::Answers(self.run())
            } else {
                Clicked::Changed
            };
        }
        if self.picked.len() >= usize::from(self.most) {
            return Clicked::Same;
        }
        self.picked.push(on);
        Clicked::Changed
    }

    fn click(&mut self, click: Click) -> Clicked {
        match click {
            Click::On { on } => self.pick(on),
            Click::Button {
                button: button @ ButtonId::Option { index },
            } if self.elsewhere.iter().any(|b| b.id == button) => {
                Clicked::Answers(Run::new(self.purpose, [Step::Index(index)]))
            }
            Click::Button {
                button: ButtonId::ShowZone { player, zone },
            } => (self.tabs.as_mut())
                .map_or(Clicked::Same, |tabs| tabs.switch(Lies { player, zone })),
            Click::Button {
                button: ButtonId::Confirm,
            } if self.asking().is_some() || (!self.answers_by_click() && self.ready()) => {
                Clicked::Answers(self.run())
            }
            // The pick asked about is taken back.
            Click::Button {
                button: ButtonId::Decline,
            } if self.asking().is_some() => {
                self.picked.clear();
                Clicked::Changed
            }
            Click::Button {
                button: ButtonId::Decline,
            } if self.purpose == Purpose::Retarget => {
                // The kept target may have left the stack and have no table element.
                Clicked::Answers(Run::new(self.purpose, [Step::Index(0)]))
            }
            Click::Button {
                button: ButtonId::Decline,
            } if self.may_target => {
                // Magic rules require choosing a legal target to put the trigger on the stack;
                // the session remembers the player declined and answers `No` on resolution.
                if let Some(&first) = self.eligible.first() {
                    self.picked = vec![first];
                }
                Clicked::Answers(self.run().with_may_answer(false))
            }
            Click::Button {
                button: ButtonId::Decline,
            } if self.declines() && !self.submits_none() => {
                self.picked.clear();
                Clicked::Answers(self.run())
            }
            _ => Clicked::Same,
        }
    }

    /// The picks that answer with what is picked: what the run opens with (the count, or the
    /// yes or no), each object as the engine offers it, and the end where the decision offers
    /// one and more could be picked.
    fn run(&self) -> Run {
        let count = u16::try_from(self.picked.len()).expect("picks fit the prompt limit");
        let yes = |yes: bool| if yes { Want::Yes } else { Want::No };
        let opens = match &self.opens {
            Opens::Picks => None,
            Opens::Count => Some(Step::One(Part::Count, Want::Number(u64::from(count)))),
            Opens::Whether => Some(Step::One(Part::Whether, yes(count > 0))),
            Opens::Instead(_) => Some(Step::One(Part::Instead, yes(self.alone()))),
        };
        let picks = match &self.pile {
            Some(pile) => Step::Upward(Part::Pick, pile.asked(&self.picked)),
            None => Step::Among(Part::Pick, self.picked.clone()),
        };
        let steps = [
            opens,
            (!self.picked.is_empty()).then_some(picks),
            // The engine asks for no end once it has as many as the prompt takes.
            (self.evidence.is_some()
                || ((self.ends || self.types_need.is_some())
                    && self.picked.len() < usize::from(self.most)))
            .then_some(Step::One(Part::Pick, Want::Done)),
        ];
        let mut run = Run::new(self.purpose, steps.into_iter().flatten());
        // A permanent with counters of two kinds asks which leaves it before the next pick.
        if self.purpose == Purpose::RemoveCountersAmong {
            run = run.waiting();
        }
        if self.may_target {
            run.with_may_answer(true)
        } else {
            run
        }
    }

    fn show(&self, view: &mut PromptView) {
        let asking = self.asking();
        // A pick that waits for its button is asked about in its title, and that button
        // answers.
        let confirming = self.says(&self.warned).filter(|_| !self.aimed.is_empty());
        view.title = (asking.or(confirming))
            .or_else(|| self.says(&self.aimed))
            .map_or_else(|| self.title.clone(), Msg::clone);
        if asking.is_some()
            && self
                .picked
                .first()
                .is_some_and(|on| self.ward_targets.contains(on))
        {
            view.subtitle = Msg::prompt_ward_warning_subtitle();
        }
        // Past the most, a click picks nothing more; with one to pick, it picks another.
        let open = self.most == 1 || self.picked.len() < usize::from(self.most);
        let tray = (self.tabs.as_ref()).map_or(self.tray.as_slice(), Tabs::cards);
        let hand = view.from.is_some_and(|lies| lies.zone == ZoneName::Hand);
        let ineligible: Vec<_> = tray
            .iter()
            .copied()
            .filter(|&slot| (hand || self.tabs.is_some()) && !self.eligible.contains(&card(slot)))
            .collect();
        let mut blocked: Vec<_> = (self.blocked_by_picks(self.matched_types()))
            .chain(self.limit.blocked(&self.picked))
            .chain(self.blocked_by_types())
            .chain(self.blocked_by_evidence())
            .chain(self.blocked_by_total())
            .collect();
        if let Some(need) = self.types_need {
            view.subtitle = Msg::prompt_exile_card_types_progress(
                i64::from(self.types_among(None).0.count_ones()),
                i64::from(need),
            );
        }
        view.marks = (self.eligible.iter())
            .filter_map(|&on| {
                if (self.tabs.as_ref()).is_some_and(|tabs| !tabs.shows(on)) {
                    return None;
                }
                if matches!(on, Subject::Object { slot } if blocked.contains(&slot)) {
                    return Some(Marked {
                        on,
                        mark: Mark::Blocked,
                    });
                }
                if self.ruled_out(on) {
                    return None;
                }
                // One that a click picks again is outlined as one still to pick.
                let selected = (self.picked.contains(&on)
                    && !(open && self.limit.again(&self.picked, on)))
                    || self.evidence_has(on);
                let mark = match (selected, &self.friendly) {
                    (true, None) => Mark::Selected,
                    (true, Some(friendly)) if friendly.contains(&on) => Mark::FriendlyTarget,
                    (true, Some(_)) => Mark::HostileTarget,
                    (false, _) if open => Mark::Eligible,
                    (false, _) => return None,
                };
                Some(Marked { on, mark })
            })
            .collect();
        // A card the pick cannot take is marked blocked too, so a click on it is refused the
        // same way as a click on a card an earlier pick rules out.
        view.marks.extend(ineligible.iter().map(|&slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Blocked,
        }));
        view.buttons = if asking.is_some() {
            vec![
                labelled(ButtonId::Confirm, Msg::prompt_own_target_yes(), true, false),
                labelled(ButtonId::Decline, Msg::prompt_own_target_no(), true, true),
            ]
        } else {
            self.buttons()
        };
        if let Some(tabs) = &self.tabs {
            tabs.show(view, &self.picked);
        }
        blocked.extend(ineligible);
        view.tray_groups.clone_from(&self.owners);
        view.body = ShapeBody::Pick {
            tray: tray.to_vec(),
            least: self.least,
            most: self.most,
            picked: self.picked.clone(),
            warned: self.warned.iter().map(|&(on, _)| on).collect(),
            blocked,
            aim: self.aim,
        };
    }

    /// The confirm button, where a click on an object does not answer, and the button that
    /// answers with nothing, where the prompt may and the confirm button does not.
    fn buttons(&self) -> Vec<PromptButton> {
        let mut buttons = self.elsewhere.clone();
        if let Some(cancel) = &self.cancel {
            buttons.push(labelled(ButtonId::Cancel, cancel.clone(), true, false));
        }
        let confirms = !self.answers_by_click();
        let ready = self.ready();
        // A sacrifice an effect requires and a target with no Submit 0 of its own show a disabled one
        // until a click answers, so the target step reads as its own prompt before a cost's.
        let target = self.friendly.is_some() && (!self.declines() || self.may_target);
        // Arena has one button for a sacrifice or a discard: the decline until something is
        // picked, then the submit.
        let one_button = self.purpose == Purpose::SacrificeOrDiscard && !self.submits_none();
        let waits = one_button && self.picked.is_empty();
        if !waits && (confirms || self.purpose == Purpose::Sacrifice || target) {
            let label = self.confirm_label(self.picked.len());
            let enabled = confirms && ready;
            // A distinct-type pick can submit at any count. Arena emphasizes Submit
            // once the last distinct type is picked (krskVfn2v5Q 23:52.0).
            let primary = enabled
                && (!self.purpose.takes_by_type() || self.picked.len() == usize::from(self.most));
            buttons.push(labelled(ButtonId::Confirm, label, enabled, primary));
        }
        if self.declines() && !self.submits_none() && (!one_button || waits) {
            let primary = confirms && !ready;
            buttons.push(labelled(
                ButtonId::Decline,
                self.decline_label(),
                true,
                primary,
            ));
        }
        buttons
    }
}
