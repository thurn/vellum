//! Where a generated run may leave out an action: a target the runner chose without asking,
//! and a cast that another answer to an earlier question takes away.

use vellum_engine::layout::Queue as _;
use vellum_engine::{Choice, Decision, DecisionKind, Layout, Step, Zone};
use vellum_scenario::{Action, Live};

use super::{Walk, act};

/// What starts the error of a witness's prelude that a question no action answers interrupts.
/// The preludes answer every question of the cards they name, so the question is the card's own:
/// one that triggers on each spell asks for a target as the first spell of a prelude is cast.
pub(in crate::derive) const INTERRUPTED: &str = "the witness's prelude: unscripted decision";

/// Plays `prelude` on `live` and returns the actions it ran.
pub(super) fn prelude<L: Layout>(
    live: &mut Live<L>,
    prelude: &[Action],
) -> Result<Vec<Action>, String> {
    let mut ran = Vec::with_capacity(prelude.len());
    for &action in prelude {
        if chosen_silently(live, action) {
            continue;
        }
        live.act(action)
            .map_err(|e| format!("the witness's prelude: {e}"))?;
        ran.push(action);
    }
    Ok(ran)
}

/// Whether `action` names a target the runner already chose: the only legal one, so that a
/// player now has priority in its place, as an opponent holding an instant does.
fn chosen_silently<L: Layout>(live: &mut Live<L>, action: Action) -> bool {
    matches!(
        action,
        Action::Answer {
            kind: DecisionKind::Target,
            ..
        }
    ) && matches!(
        live.position(action),
        Ok(Step::Decide(d)) if d.kind == DecisionKind::Priority
    )
}

/// Takes `action` in `walk`, saying whether the walk ends there. A run that answers an
/// earlier question another way (`retried`) may no longer be offered the cast its opening
/// found: it is left out as unavailable, as a recipe's optional action is.
pub(super) fn act_in_run<L: Layout>(
    walk: &mut Walk<L>,
    action: Action,
    retried: bool,
) -> Result<bool, String> {
    match act(&mut walk.live, &mut walk.run.actions, action) {
        Err(_) if retried && matches!(action, Action::Cast { .. }) => {
            walk.run.unavailable = true;
            Ok(true)
        }
        ended => ended,
    }
}

/// A target or a chosen object among candidates that all have one name, as a creature and the
/// token that copies it do, or two tokens: a script names a card, so the run goes on with the one
/// its action picks. Where either pick of a chosen object gives the same game, as with two like
/// materials of a craft, an oracle that picks the other agrees and the run is kept. Else no script
/// can say which is meant, and the run is left out.
pub(super) fn one_of_alike<L: Layout>(walk: &mut Walk<L>, d: &Decision<L>) -> Option<Action> {
    let choices = || (0..d.len()).map(Choice::at);
    let mut names = choices().map(|c| walk.live.name_of(d, c));
    let first = names.next().flatten()?;
    if !names.all(|name| name == Some(first)) {
        return None;
    }
    let s = walk.live.state();
    let slots = choices()
        .map(|c| {
            d.candidates
                .object(c)
                .or_else(|| d.candidates.option(c).and_then(|o| o.object_named(s)))
        })
        .collect::<Option<Vec<_>>>();
    // A spell or ability with a target may mean one of the two and not the other.
    let interchangeable = d.kind == DecisionKind::ChooseObject
        && s.stack().iter().all(|entry| entry.targets.is_empty())
        && slots.is_some_and(|slots| {
            slots.windows(2).all(|pair| {
                let (a, b) = (pair[0], pair[1]);
                let (x, y) = (s.object(a), s.object(b));
                x.zone() == y.zone()
                    && x.owner() == y.owner()
                    && s.controller(a) == s.controller(b)
                    && x.flags() == y.flags()
                    && x.is_token() == y.is_token()
                    && x.damage() == y.damage()
                    && x.counters() == y.counters()
                    // What effects give it, as "+3/+3 until end of turn" does to one.
                    && (!x.on_battlefield() || s.derived(a) == s.derived(b))
                    && x.combat() == y.combat()
                    && x.attachment() == y.attachment()
                    && !s.battlefield().iter().any(|&other| {
                        let host = s.object(other).attached_to();
                        host == Some(a) || host == Some(b)
                    })
            })
        });
    walk.run.unavailable |= !interchangeable;
    walk.live.picks(d).first().map(|&(_, action)| action)
}

/// The answer to a choice among cards in exile, or in one graveyard, where each shares its name with
/// another, as the player who returns one of several exiled basic lands at each of their upkeeps
/// has it, or who exiles seven cards from a graveyard with two of each. Face-up
/// cards of one name and owner there are alike ([`vellum_scenario`] and the oracles find either by
/// its name), so the run goes on with the first.
pub(super) fn one_of_like_cards<L: Layout>(walk: &Walk<L>, d: &Decision<L>) -> Option<Action> {
    let s = walk.live.state();
    let slots = || (0..d.len()).map(|i| d.candidates.object(Choice::at(i)));
    let exiled = slots().all(|slot| {
        slot.is_some_and(|slot| {
            s.object(slot).zone() == Zone::Exile && !s.object(slot).face().is_face_down()
        })
    });
    let owner = slots().next().flatten().map(|slot| s.object(slot).owner());
    let one_graveyard = slots().all(|slot| {
        slot.is_some_and(|slot| {
            s.object(slot).zone() == Zone::Graveyard && Some(s.object(slot).owner()) == owner
        })
    });
    ((exiled || one_graveyard) && d.kind == DecisionKind::ChooseObject)
        .then(|| walk.live.picks(d).first().map(|&(_, action)| action))
        .flatten()
}
