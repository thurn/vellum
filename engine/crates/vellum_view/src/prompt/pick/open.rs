//! Open an object picker from the decision and the cards it offers.

use vellum_engine::card::Purpose;
use vellum_engine::{Layout, SlotId as _, target_takes};
use vellum_messages::Msg;

use super::object;
use super::offered::{self, offered_targets, with_stand_ins};
use super::sight::lie_in_sight;
use super::zone::target_tray;
use super::{
    AboutEarlier, Objects, Opens, PartName, Table, Tabs, costs, limits, owners, target_words,
    together, untap,
};
use crate::protocol::{DecisionView, Side, ZoneName};
use crate::script::Subject;

impl Objects {
    /// A choice of targets, opening at its count or at its first target. A count is taken
    /// with the targets: the player picks them and the run announces how many.
    pub(super) fn targets<L: Layout>(table: &Table<'_, L>, decision: &DecisionView) -> Objects {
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
            about_earlier: AboutEarlier::Other,
            elsewhere: Vec::new(),
        }
    }

    /// A choice among cards and permanents for an effect or a rule: an untap of lands, the
    /// legend to keep, a card. Permanents and spells are picked where they lie, as Arena picks
    /// the lands of an untap on the battlefield however many there are. Cards in any other zone
    /// — a graveyard, exile, a hand or a library — are laid out in a tray so every eligible
    /// card is shown prominently, as Arena's "Choose One" browser shows cards exiled with
    /// Currency Converter (`WCknTZNbraE 53:53.0`, `5UHzpVvUkfI 25:17.0`, `3sEoP_s4DQE 27:06.0`).
    pub(super) fn on_table<L: Layout>(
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
            about_earlier: about_earlier(table, purpose),
            elsewhere: Vec::new(),
        }
    }
}

/// Whether a pick for `purpose` is one that its resolving ability shows the earlier picks to.
fn about_earlier<L: Layout>(table: &Table<'_, L>, purpose: Purpose) -> AboutEarlier {
    let shown = purpose == Purpose::Choose
        && (table.s.stack().last())
            .and_then(|entry| entry.ability_in(table.t))
            .is_some_and(vellum_card::Ability::shows_earlier_picks);
    if shown {
        AboutEarlier::Picks
    } else {
        AboutEarlier::Other
    }
}
