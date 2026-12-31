//! Results of dice stored on a permanent, and rolled again
//! ([`ChoiceEffect::StoreRollResults`](vellum_card::ChoiceEffect::StoreRollResults),
//! [`ChoiceEffect::RerollStoredResults`](vellum_card::ChoiceEffect::RerollStoredResults)).
//!
//! Implements: CR 706.8b, CR 706.8c

use vellum_card::{Objects, Prompt, Purpose};

use super::{MOST_DICE, together};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{DecisionKind, Opt};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::ObjectRef;

/// The permanent `object` names, which is always the ability's own ([CR 706.8c]): "If a permanent has
/// an ability that stores results on it and another ability that refers to the stored results, those
/// abilities are linked." None once it has left the battlefield. Tokens that store results are
/// never stacked, so it is one permanent.
///
/// [CR 706.8c]: https://yawgatog.com/resources/magic-rules/#R7068c
fn permanent<L: Layout>(run: &Run<'_, '_, L>, object: Objects) -> Option<ObjectRef<L>> {
    let slot = run.scene().objects(object).min(|slot| slot)?;
    let permanent = run.state().object_ref(slot);
    run.state().permanent(permanent).map(|_| permanent)
}

/// "Roll five six-sided dice and store those results on it": the controller rolls `count` dice with
/// `sides` faces at one time. The ability does as much as it can (see CR 609.3), so the dice are
/// rolled even where `object` is on the battlefield no more, and their results are then stored on
/// nothing: a card that returned is another object (see CR 400.7).
#[cold]
#[inline(never)]
pub(crate) fn store<L: Layout>(
    run: &mut Run<'_, '_, L>,
    object: Objects,
    (count, sides): (u8, u8),
) -> Result<Outcome<L>, Stop> {
    let permanent = permanent(run, object);
    let (you, source) = (run.you(), run.resolution().source());
    let results = together(run, you, source, (i64::from(count), sides))?;
    if let Some(permanent) = permanent.filter(|&permanent| run.state().is_current(permanent)) {
        let game = run.game();
        for &result in &results {
            game.state.store_die(permanent.slot, sides, result)?;
        }
        crate::continuous::layers::rederive(game.state, game.table)?;
    }
    let stored = u32::try_from(results.len()).map_err(|_| Full::here())?;
    Ok(Outcome::of(Bitboard::EMPTY, stored)?)
}

/// "You may reroll any number of this creature's stored results." The controller chooses every one
/// of them before any die is rolled (see CR 608.2d), and those of one kind of die are rolled at one
/// time ([CR 706.8b]): "If one kind of die is noted for more than one of those results, roll that
/// many of that kind of die." Nothing chosen rolls nothing. The outcome is how many were rerolled.
///
/// [CR 706.8b]: https://yawgatog.com/resources/magic-rules/#R7068b
#[cold]
#[inline(never)]
pub(crate) fn reroll<L: Layout>(
    run: &mut Run<'_, '_, L>,
    object: Objects,
) -> Result<Outcome<L>, Stop> {
    let Some(permanent) = permanent(run, object) else {
        return Ok(Outcome::NOTHING);
    };
    let chosen = choose(run, permanent)?;
    let (you, source) = (run.you(), run.resolution().source());
    let mut kinds: Vec<u8> = Vec::new();
    for &(_, sides) in &chosen {
        if !kinds.contains(&sides) {
            kinds.push(sides);
        }
    }
    for sides in kinds {
        let places: Vec<usize> = (chosen.iter())
            .filter(|&&(_, kind)| kind == sides)
            .map(|&(place, _)| place)
            .collect();
        let count = i64::try_from(places.len()).unwrap_or(MOST_DICE);
        let results = together(run, you, source, (count, sides))?;
        let game = run.game();
        if game.state.is_current(permanent) {
            for (place, result) in places.into_iter().zip(results) {
                (game.state).replace_stored_die(permanent.slot, place, result)?;
            }
            crate::continuous::layers::rederive(game.state, game.table)?;
        }
    }
    let rerolled = u32::try_from(chosen.len()).map_err(|_| Full::here())?;
    Ok(Outcome::of(Bitboard::EMPTY, rerolled)?)
}

/// The places of the results on `permanent` that the controller chooses to reroll, each with the
/// kind of its die ([`Purpose::RerollStoredDice`]). They are asked for in the order of their places,
/// so that one set of dice is one sequence of answers.
fn choose<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanent: ObjectRef<L>,
) -> Result<Vec<(usize, u8)>, Stop> {
    let stored = run.state().stored_dice(permanent.slot);
    let mut chosen = Vec::new();
    let mut from = 0;
    while from < stored.len() {
        let mut options = vec![Opt::Done];
        for place in from..stored.len() {
            let place = <L::Count as vellum_kernel::Number>::try_from_u64(place as u64);
            options.push(Opt::Number(place.ok_or_else(Full::here)?));
        }
        let you = run.you();
        let prompt = Prompt::new(Purpose::RerollStoredDice);
        let about = Bitboard::single(permanent.slot);
        let (game, resolution) = run.resolving();
        let kind = DecisionKind::Mode;
        let answer = choices::option(game, resolution, you, kind, options, prompt, about)?;
        let Opt::Number(place) = answer else {
            break;
        };
        let place = usize::try_from(vellum_kernel::Number::to_i64(place))
            .expect("an answer among the options");
        chosen.push((place, stored[place].0));
        from = place + 1;
    }
    Ok(chosen)
}
