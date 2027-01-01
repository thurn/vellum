//! Every card spec moment opens from the seat it was recorded for and plays to its end.

use app_client::driver::Duration;
use kit_base::data::profiles::SizeClass;
use vellum_inspect::pages::{self, Windows};
use vellum_inspect::runner::{caught, each};
use vellum_inspect::{recordings, stress};
use vellum_protocol::Seat;
use vellum_protocol::protocol::Side;

/// Card spec moments that the recorder (`vellum_cli`) cannot record, each with the start of the
/// reason the pack gives. A moment listed here that now records fails the test, so that the
/// entry is removed with the fix.
const NOT_RECORDED: &[(&str, &str)] = &[];

/// Step size for advancing a spec recording to completion. `Page::advance_to` still stops at
/// every view release, reply delay and animation end (`Wake::At`), so a coarser step skips only
/// intermediate animation frames that this test does not inspect.
const STEP: Duration = Duration::from_millis(64);

/// The most steps a recording may take to end: a recording that has not ended by then is stuck.
const MOST_STEPS: u32 = 25_000;

/// The card spec moments, as `<card>/<moment>` with the seat each is recorded for. Fixtures
/// and stress boards have no slash in their names.
fn moments() -> Vec<(String, Seat)> {
    recordings::names()
        .expect("the pack opens")
        .into_iter()
        .filter(|(name, _)| name.contains('/') && stress::Board::parse(name).is_none())
        .collect()
}

/// `Ok` when the moment opens and plays to its end, else why not.
fn play(name: &str, seat: Seat) -> Result<(), String> {
    let side = match seat {
        Seat::P0 => Side::YOU,
        Seat::P1 => Side::OPPONENT,
        other => panic!("a spec moment has two seats, not seat {other}"),
    };
    caught(|| {
        let mut page = pages::uncached_page(
            name,
            side,
            SizeClass::Regular,
            Windows::Class(SizeClass::Regular).windows()[1].size,
        )?;
        page.set_tick(STEP);
        for _ in 0..MOST_STEPS {
            if page.ended() {
                return Ok(());
            }
            page.step(STEP);
        }
        Err(format!("{name}: has not ended after {MOST_STEPS} steps"))
    })
    .and_then(|played| played)
}

#[test]
fn every_card_spec_moment_opens_and_plays_to_its_end() {
    let moments = moments();
    assert!(
        moments.len() > 1000,
        "only {} card spec moments in the pack",
        moments.len()
    );
    let results = each(&moments, |(name, seat)| play(name, *seat));
    let mut problems = Vec::new();
    for ((name, seat), result) in moments.iter().zip(results) {
        let known = NOT_RECORDED.iter().find(|(known, _)| known == name);
        match (result, known) {
            (Ok(()), Some(_)) => problems.push(format!(
                "{name} ({seat:?}) now plays: remove it from NOT_RECORDED"
            )),
            (Err(why), None) => problems.push(format!("{name} ({seat:?}): {why}")),
            (Err(why), Some((_, reason))) if !why.contains(reason) => problems.push(format!(
                "{name} ({seat:?}) fails for another reason than {reason:?}: {why}"
            )),
            (Ok(()), None) | (Err(_), Some(_)) => {}
        }
    }
    assert!(
        problems.is_empty(),
        "{} moments do not open:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// Changing the attackers of three blockers in one beat must leave the tapped
/// creature that activated the ability in its resting place.
#[test]
fn only_the_exchanged_blockers_move() {
    use app_client::driver::{Moment, Name};
    use vellum_protocol::script::BLOCKER_CHANGES_ATTACKER;

    for side in [Side::YOU, Side::OPPONENT] {
        for class in [SizeClass::Regular, SizeClass::Compact] {
            let size = Windows::Class(class).windows()[0].size;
            let mut page = pages::page(
                "general-jarkeld/exchanges-two-blockers-for-one",
                side,
                class,
                size,
            )
            .expect("the two-for-one exchange");
            let changes: Vec<_> = page
                .timeline()
                .into_iter()
                .filter(|step| step.case.as_deref() == Some(BLOCKER_CHANGES_ATTACKER))
                .collect();
            assert_eq!(changes.len(), 3);
            let first = &changes[0];
            let exchange = page
                .steps()
                .into_iter()
                .find(|step| {
                    matches!(step.name, Name::Step(view, beat, index)
                    if (view as usize, beat as usize, index as usize)
                        == (first.view, first.beat, first.index))
                })
                .expect("the exchange plays");
            let mut pose = |time| {
                page.seek(&Moment::At(Duration(time)))
                    .expect("a replay time");
                let card = page.find(r#"card "General Jarkeld""#);
                page.frame().resolved[card.index as usize]
                    .pose
                    .expect("a permanent")
            };
            let before = pose(exchange.from - 1);
            for time in [exchange.from, exchange.middle, exchange.to] {
                assert_eq!(pose(time), before, "{side:?} {class:?} at {time}");
            }
        }
    }
}

/// Two copies that a squad trigger makes enter together beside the original. The original and the
/// creature beside it stay where they are from before the copies' beat until the trigger has left
/// the stack, and every creature can be pressed then and once the row has moved to its centre.
#[test]
fn squad_copies_enter_beside_creatures_that_stay_in_place() {
    use app_client::driver::{Moment, Name};
    use vellum_protocol::script::Verb;

    // The original, the creature that was there before it, and the two copies.
    const CREATURES: [&str; 4] = ["card #8", "card #20", "card #512", "card #513"];

    for side in [Side::YOU, Side::OPPONENT] {
        for class in [SizeClass::Regular, SizeClass::Compact] {
            let size = Windows::Class(class).windows()[0].size;
            let mut page = pages::page(
                "ruthless-radrat/chooses-eight-of-nine-cards-for-squad",
                side,
                class,
                size,
            )
            .expect("the squad recording");
            let timeline = page.timeline();
            let copies: Vec<_> = (timeline.iter())
                .filter(|step| step.verb == Verb::Appear)
                .collect();
            assert_eq!(copies.len(), 2, "{side:?} {class:?}");
            let (view, beat) = (copies[0].view, copies[0].beat);
            assert_eq!((copies[1].view, copies[1].beat), (view, beat));
            // The trigger leaves the stack in the first beat after the copies' that removes
            // something.
            let gone = (timeline.iter())
                .find(|step| (step.view, step.verb) == (view, Verb::Vanish) && step.beat > beat)
                .expect("the trigger leaves the stack");
            let steps = page.steps();
            let time = |view: usize, beat: usize, index: usize| {
                let step = (steps.iter())
                    .find(|step| {
                        matches!(step.name, Name::Step(v, b, i)
                        if (v as usize, b as usize, i as usize) == (view, beat, index))
                    })
                    .expect("the step plays");
                (step.from, step.to)
            };
            let (_, before) = time(view, beat - 1, 0);
            let (_, entered) = time(view, beat, 1);
            let (_, left) = time(view, gone.beat, gone.index);

            let mut pose = |at: u64, card: &str| {
                page.seek(&Moment::At(Duration(at))).expect("a replay time");
                let card = page.find(card);
                page.frame().resolved[card.index as usize]
                    .pose
                    .expect("a permanent")
            };
            for card in &CREATURES[..2] {
                let stood = pose(before, card);
                let mut at = before;
                while at < left {
                    assert_eq!(pose(at, card), stood, "{card} {side:?} {class:?} at {at}");
                    at += 15_000_000;
                }
                assert_eq!(
                    pose(left, card),
                    stood,
                    "{card} {side:?} {class:?} at {left}"
                );
            }
            let end = "end".parse().expect("a named moment");
            for moment in [Moment::At(Duration(entered)), end] {
                page.seek(&moment).expect("a replay time");
                for card in CREATURES {
                    // Panics if other cards cover the whole card. A phone piles the copies, and
                    // the pile is pressed through its top card.
                    page.hover(card);
                }
            }
        }
    }
}
