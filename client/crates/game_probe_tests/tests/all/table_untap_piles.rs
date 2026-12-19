//! A crowded creatures row through an untap beat followed by a beat of `set`s that each clear
//! one token's summoning sickness: every card of the row is drawn where the segments the steps
//! gave it put it, at every frame.
//!
//! Each `set` lands every card of the row it places again with a segment that takes no time,
//! so a beat of fifteen of them gives every card fifteen segments that begin together. They
//! used to fill the card's track, which then dropped the segments that held the card before
//! the script and slid it after the untap. Until the beat of `set`s began, a pile of full-size
//! tokens was drawn where one of those `set`s left it, over an Ocelot Pride still drawn at the
//! smaller size of the steps before, so no press could reach the Ocelot Pride.

use crate::common::{MS, empty_frame, frame, show};
use game_play::play::Show;
use kit_base::pose::Segment;
use kit_space::motion::pose_at;
use vellum_protocol::GameUpdate;
use vellum_protocol::protocol::{
    CardType, ObjectId, ObjectView, PowerToughness, Side, Step as TurnStep, ZoneName,
};
use vellum_protocol::script::{Act, Fact, Table as Played, time_script};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

/// Adds an opponent's creature named `name`, `tapped` or not and summoning sick or not.
fn creature(builder: &mut ViewBuilder, name: &str, tapped: bool, sick: bool) -> ObjectId {
    let card = builder.card(ZoneName::Battlefield, Side::OPPONENT, name);
    card.types = vec![CardType::Creature];
    card.pt = Some(PowerToughness {
        power: 1,
        toughness: 1,
    });
    card.token = name.ends_with("Token");
    card.tapped = tapped;
    card.summoning_sick = sick;
    card.slot
}

/// The opponent's table as their untap step begins: two tapped Ocelot Prides and a summoning
/// sick one, a tapped Ajani, Nacatl Pariah and Cat Warrior token, two tapped Cat tokens and
/// fourteen summoning sick ones, with tapped lands.
fn before() -> GameUpdate {
    let mut builder = ViewBuilder::new();
    for side in [Side::YOU, Side::OPPONENT] {
        for _ in 0..5 {
            builder.card(ZoneName::Library, side, "Plains");
        }
    }
    for name in ["Plains", "Scrubland"] {
        let land = builder.card(ZoneName::Battlefield, Side::OPPONENT, name);
        land.types = vec![CardType::Land];
        land.tapped = true;
    }
    builder
        .card(ZoneName::Battlefield, Side::OPPONENT, "Karakas")
        .types = vec![CardType::Land];
    creature(&mut builder, "Ocelot Pride", false, true);
    for _ in 0..2 {
        creature(&mut builder, "Ocelot Pride", true, false);
    }
    creature(&mut builder, "Ajani, Nacatl Pariah", true, false);
    creature(&mut builder, "Cat Warrior Token", true, false);
    for _ in 0..2 {
        creature(&mut builder, "Cat Token", true, false);
    }
    for _ in 0..14 {
        creature(&mut builder, "Cat Token", false, true);
    }
    builder.update()
}

/// The untap step, as the session scripts it: one beat that untaps every tapped permanent, a
/// beat that begins the upkeep, and a beat of one `set` for each summoning sick creature that
/// clears its summoning sickness.
fn untap(before: &GameUpdate) -> GameUpdate {
    let mut after = before.view.clone();
    let mut untaps = Vec::new();
    let mut recovered = Vec::new();
    for object in after
        .objects
        .iter_mut()
        .filter(|object| object.zone == ZoneName::Battlefield)
    {
        if object.tapped {
            object.tapped = false;
            untaps.push(Act::Tap {
                object: object.clone(),
            });
        } else if object.summoning_sick {
            object.summoning_sick = false;
            recovered.push(Act::Set {
                fact: Fact::Object {
                    object: object.clone(),
                },
            });
        }
    }
    let upkeep = Act::Set {
        fact: Fact::Turn {
            number: 2,
            own_number: 1,
            active: Side::OPPONENT,
            step: TurnStep::Upkeep,
        },
    };
    after.script = Some(
        ScriptBuilder::default()
            .beat(untaps)
            .beat([upkeep])
            .beat(recovered)
            .build(),
    );
    GameUpdate {
        session: before.session,
        view: after,
    }
}

/// A show that has taken `before` at rest and keeps records of the scripts after it.
fn shown(before: &GameUpdate) -> Show {
    let mut show = show();
    let mut start = before.clone();
    start.view.script = Some(ScriptBuilder::reset().build());
    show.push(Box::new(start), Vec::new());
    frame(&mut show, &mut empty_frame(), 0);
    show.record();
    show
}

/// Every frame draws each creature where all the segments the steps gave it put it, and as the
/// untap beat ends, before the `set`s begin, every creature of the row is drawn at one size.
#[test]
fn every_card_of_a_row_stays_on_its_segments_through_a_beat_of_sets() {
    let before = before();
    let after = untap(&before);
    let script = after.view.script.clone().expect("a script");
    let timings = time_script(&script, &Played::of(&before.view));
    let creatures: Vec<usize> = (before.view.objects.iter())
        .filter(|object| object.types.contains(&CardType::Creature))
        .map(|object: &ObjectView| usize::from(object.slot.0))
        .collect();
    // Placing only the groups each step changed is checked against placing every group after
    // every step (`Motion::commit`), since the show keeps records.
    let mut show = shown(&before);
    show.push(Box::new(after), timings);
    let mut scratch = empty_frame();
    let mut drawn = Vec::new();
    for t in (100..=2_000).step_by(5) {
        let now = t * MS;
        frame(&mut show, &mut scratch, now);
        for &slot in &creatures {
            drawn.push((
                now,
                slot,
                show.pose(slot, now).expect("a creature is drawn"),
            ));
        }
    }
    let history = show.history();
    assert_eq!(history.len(), 1, "one script was played");
    let record = &history[0];
    let segments = |slot: usize| -> Vec<Segment> {
        record
            .track(slot)
            .iter()
            .map(|record| record.segment)
            .collect()
    };
    for &(now, slot, pose) in &drawn {
        let Some(clock) = record.clock(now).filter(|&clock| clock <= record.end) else {
            continue;
        };
        let given = pose_at(&segments(slot), clock);
        assert!(
            pose.position.distance(given.position) < 1e-3
                && (pose.scale - given.scale).abs() < 1e-4,
            "at {} ms of the script, #{slot} is drawn at {pose:?}, but its segments put it at \
             {given:?}",
            clock / MS
        );
    }
    // The last frame before the beat of sets begins, while the upkeep begins and every card
    // of the row rests where the untap beat left it.
    let sets = (record.steps.iter())
        .find(|step| step.beat == 2)
        .expect("a beat of sets");
    let last = (drawn.iter())
        .map(|&(now, ..)| now)
        .filter(|&now| record.clock(now).is_some_and(|clock| clock < sets.from))
        .max()
        .expect("a frame before the sets");
    let scales: Vec<f32> = (drawn.iter())
        .filter(|&&(now, ..)| now == last)
        .map(|(_, _, pose)| pose.scale)
        .collect();
    assert!(
        scales.iter().all(|scale| (scale - scales[0]).abs() < 1e-4),
        "just before the sets, the row's creatures are drawn at sizes {scales:?}"
    );
}
