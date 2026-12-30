//! The order of a view's steps and what stays put: what the old board's checks
//! held by watching flights, which on the stage is the session's script. Each test here holds
//! one of those checks (`ui/scripts/interactions.mjs`, deleted at the cut-over, by-w8gv.21.65)
//! to a script written by hand:
//!
//! - "a cast stays on the stack while its graveyard exile cost plays" and "mana payment
//!   precedes graveyard exile departures": [`a_costs_mana_is_paid_before_its_cards_leave`].
//! - "resolution payment mana reaches its spell before it leaves":
//!   [`mana_paid_as_a_spell_resolves_streaks_into_it_before_it_leaves`].
//! - "Staff's Spirit and story counter triggers play in sequence":
//!   [`two_abilities_of_one_source_each_emerge_as_their_own`].
//! - "pending Counterspell preserves only Mana Tithe's committed link":
//!   [`a_spell_waiting_on_its_target_keeps_the_arrow_under_it`].
//! - "self-target is green": [`an_ability_aimed_at_its_own_controller_draws_a_friendly_line`].
//!
//! The rest of that bead's checks are held elsewhere: "a beneficial own permanent target
//! submits directly" by `tests/clicks.rs`
//! (`a_target_of_ones_own_that_is_helped_is_picked_unasked`); "opponent hand stays parked
//! during a private choice" and "an opponent searching keeps their library parked" by the
//! verb suite's `lift` case (`ui/scripts/verb-cases.mjs`); "simultaneous exile departures
//! span three hundred milliseconds" and "a nameless two-two token shows the Double Masters
//! Copy art" with no browser (`ui/scripts/stage-zones.test.mjs`,
//! `ui/scripts/card-records.test.mjs`).

use crate::common;
use crate::common::fixtures::{
    OCULUS_EXILES_SIX_CARDS, STAFF, TITHE_PAYMENT, TWO_EQUIPPED_CREATURES_DIE,
};
use crate::play;

use common::{script, text, views, views_heard};
use play::{Casts, Play};
use vellum_cards::names::{
    BLOOD_ARTIST, COUNTERSPELL, FOREST, GEMRAZER, GET_LOST, GRIZZLY_BEARS, ISLAND,
    JACE_WIELDER_OF_MYSTERIES, LEONIN_SCIMITAR, MANA_CRYPT, MANA_TITHE, MINDLEECHER,
    OTRIMI_THE_EVER_PLAYFUL, PLAINS, SWAMP,
};
use vellum_engine::TurnStep;
use vellum_engine::card::{Castings, FaceIx, Purpose};
use vellum_scenario::prelude::{ME, THEM};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_session::CandidateIndex;
use vellum_session::protocol::ObjectId;
use vellum_session::protocol::{Candidate, PlayerView, Side, StackItem, ZoneName};
use vellum_session::script::{Act, Screen};

/// Soul Seizer turns over where it stands and only then flies to the creature it is attached to.
/// Turning over afterwards, it covered the creature it already lay under.
#[test]
fn a_permanent_transforms_before_it_is_attached() {
    use vellum_cards::names::{GRIZZLY_BEARS, SOUL_SEIZER};
    use vellum_scenario::prelude::{Resolve, advance_to};

    const SCENE: Scenario = Scenario::new("Soul Seizer haunts a creature")
        .battlefield(P0, &[SOUL_SEIZER])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SOUL_SEIZER),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
        ]);
    let recorded = views(&SCENE, |_, _, _| {});
    for seat in 0..2 {
        let steps: Vec<_> = (recorded.iter())
            .filter_map(|views| views[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().enumerate())
            .flat_map(|(beat, steps)| steps.iter().map(move |step| (beat, step)))
            .filter_map(|(beat, step)| match &step.act {
                Act::Flip { object } => Some(("flip", object.attached_to.is_some(), beat)),
                Act::Fly { object, .. } if object.attached_to.is_some() => {
                    Some(("fly", true, beat))
                }
                _ => None,
            })
            .collect();
        let [("flip", false, turned), ("fly", true, moved)] = steps[..] else {
            panic!("seat {seat}: {steps:?}");
        };
        assert!(turned < moved, "seat {seat}: the flight waits for the flip");
    }
}

/// Both seats see the Army enter at 0/0 and grow only as its two counters arrive.
#[test]
fn amass_counts_the_new_armys_power_and_toughness_once() {
    use vellum_cards::names::{INVADE_THE_CITY, MOUNTAIN};
    use vellum_scenario::prelude::{ME, Resolve};
    use vellum_session::script::Tally;

    const SCENE: Scenario = Scenario::new("Amass with two instants in the graveyard")
        .graveyard(P0, &[COUNTERSPELL; 2])
        .hand(P0, &[INVADE_THE_CITY])
        .battlefield(P0, &[ISLAND, MOUNTAIN, PLAINS])
        .actions(&[ME.casts(INVADE_THE_CITY), Resolve]);
    let recorded = views(&SCENE, |_, _, _| {});
    for seat in 0..2 {
        let stats: Vec<_> = recorded
            .iter()
            .filter_map(|views| views[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| match &step.act {
                Act::Appear { object, .. }
                | Act::Count {
                    tally: Tally::Counters { object, .. },
                } => object.pt.map(|pt| (pt.power, pt.toughness)),
                _ => None,
            })
            .collect();
        assert_eq!(stats, [(0, 0), (2, 2)]);
    }
}

/// Generic motion checks allow a flight into a hidden zone. After meld, neither seat
/// should see the other component follow the combined permanent out of exile.
#[test]
fn meld_has_only_one_arrival_from_exile() {
    use vellum_cards::names::{BRUNA_THE_FADING_LIGHT, GISELA_THE_BROKEN_BLADE};
    use vellum_scenario::prelude::{Resolve, advance_to};

    const SCENE: Scenario = Scenario::new("Meld at the end step")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[GISELA_THE_BROKEN_BLADE, BRUNA_THE_FADING_LIGHT])
        .library(P0, &[PLAINS; 2])
        .library(P1, &[ISLAND; 2])
        .actions(&[advance_to(1, TurnStep::End), Resolve]);
    let recorded = views(&SCENE, |_, _, _| {});
    for seat in 0..2 {
        let arrivals: Vec<_> = recorded
            .iter()
            .filter_map(|views| views[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| match &step.act {
                Act::Fly {
                    from: ZoneName::Exile,
                    object,
                    ..
                } => Some((object.name.as_deref(), object.zone)),
                _ => None,
            })
            .collect();
        assert_eq!(
            arrivals,
            [(Some("Brisela, Voice of Nightmares"), ZoneName::Battlefield)]
        );
    }
}

/// A view's script as text.
fn written(view: &PlayerView) -> String {
    view.script.as_ref().expect("a view's script").to_string()
}

/// Answers the open decision with the candidate `wanted` names and plays on to the human's
/// next decision: the scripts of every view sent on the way, as text.
fn played(play: &mut Play, wanted: impl Fn(&Candidate) -> bool) -> String {
    let decision = play.decision();
    let index = (decision.candidates.iter())
        .position(|c| wanted(&c.option))
        .expect("the candidate");
    let answer = (play.game)
        .answer(decision.id, CandidateIndex(index as u16))
        .unwrap();
    play.game.choose(answer);
    let mut scripts = String::new();
    while let Some(view) = play.game.next_view() {
        scripts += &written(&view);
        play.view = view;
    }
    scripts
}

/// The caster sees the opposing enchantment become a creature while the spell that
/// triggered it is still on the stack, even when both resolve in one update.
#[test]
fn an_enchantment_becomes_a_creature_before_the_creature_spell_resolves() {
    use vellum_cards::names::{GRIZZLY_BEARS, OPAL_GUARDIAN};

    const SCENE: Scenario = Scenario::new("A creature spell wakes an enchantment")
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[OPAL_GUARDIAN])
        .library(P0, &[FOREST; 6])
        .library(P1, &[PLAINS; 6]);
    let mut play = Play::scenario(&SCENE);
    let mut script = played(&mut play, |c| matches!(c, Candidate::Cast { .. }));
    while !play.view.stack.is_empty() {
        script += &played(&mut play, |c| *c == Candidate::Pass);
    }
    let at = |step: &str| {
        script
            .find(step)
            .unwrap_or_else(|| panic!("no {step} in {script}"))
    };
    let trigger = at("stack>gone resolve");
    let creature = at("(Opal Guardian) pt 3/4");
    let spell = at("(Grizzly Bears) stack>battlefield");
    assert!(trigger < creature && creature < spell, "{script}");
}

/// The caster can pass through both resolutions in one update. The creature grows before
/// the spell deals damage, as it does above Arrow Storm (Arena, `K4pLirrqGmg` 43:49).
#[test]
fn prowess_changes_the_source_before_the_spell_deals_damage() {
    use vellum_cards::names::{LIGHTNING_BOLT, MONASTERY_SWIFTSPEAR, MOUNTAIN};

    const SCENE: Scenario = Scenario::new("A cast triggers prowess")
        .battlefield(P0, &[MONASTERY_SWIFTSPEAR, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LIGHTNING_BOLT; 2])
        .library(P0, &[MOUNTAIN; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::scenario(&SCENE);
    played(&mut play, |c| matches!(c, Candidate::Cast { .. }));
    let script = played(&mut play, |c| {
        *c == Candidate::Player {
            player: Side::OPPONENT,
        }
    });
    let at = |step: &str| {
        script
            .find(step)
            .unwrap_or_else(|| panic!("no {step} in {script}"))
    };
    let trigger = at("stack>gone resolve");
    let bonus = at("(Monastery Swiftspear) pt 2/3");
    let damage = at("> opponent damage 3");
    assert!(trigger < bonus && bonus < damage, "{script}");
}

/// Three coins won in a run leave three triggers that each double Okaun, and all of them resolve
/// in one update. Each shows its own result before the next one resolves.
#[test]
fn each_doubling_shows_as_its_trigger_resolves() {
    use vellum_cards::names::{MOUNTAIN, OKAUN_EYE_OF_CHAOS};

    // This seed's first three flips are won and its fourth is lost.
    const SCENE: Scenario = Scenario::new("Three flips won in a row")
        .seed(3)
        .battlefield(P0, &[OKAUN_EYE_OF_CHAOS])
        .hand(P0, &[MOUNTAIN])
        .library(P0, &[MOUNTAIN; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::scenario(&SCENE);
    let script = played(&mut play, |c| matches!(c, Candidate::Pass));
    // The run's own ability leaves first, and then each trigger with what it did.
    let steps: Vec<&str> = (script.lines())
        .filter_map(|step| match step.split_once(" pt ") {
            Some((_, pt)) => Some(pt),
            None => step.starts_with("vanish").then_some("resolved"),
        })
        .collect();
    assert_eq!(
        steps,
        [
            "resolved", "resolved", "6/6", "resolved", "12/12", "resolved", "24/24"
        ],
        "{script}"
    );
}

/// Resolve passes on just the trigger. The opponent can still counter the spell
/// under it after seeing the bonus (Arena, `K4pLirrqGmg` 1:21:12–1:21:14).
#[test]
fn prowess_leaves_the_spell_open_to_a_response() {
    use vellum_cards::names::MONASTERY_SWIFTSPEAR;
    use vellum_session::prompt::ButtonId;

    const SCENE: Scenario = Scenario::new("Respond to a cast with prowess")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 2])
        .hand(P0, &[COUNTERSPELL])
        .battlefield(P1, &[MONASTERY_SWIFTSPEAR])
        .hand(P1, &[MANA_CRYPT])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[PLAINS; 6]);
    let mut play = Play::against(&SCENE, Some(Box::new(Casts)));
    let source = play.named(MONASTERY_SWIFTSPEAR, ZoneName::Battlefield, Side::OPPONENT)[0];
    let spell = play.named(MANA_CRYPT, ZoneName::Stack, Side::OPPONENT)[0];
    assert!(matches!(
        play.view.stack.as_slice(),
        [StackItem::Spell { slot, .. }, StackItem::Ability { source: Some(s), triggered: true, .. }]
            if *slot == spell && *s == source
    ));
    assert_eq!(play.object(source).pt.unwrap().power, 1);
    assert_eq!(play.press(ButtonId::Decline), None);
    assert!(
        matches!(play.view.stack.as_slice(), [StackItem::Spell { slot, .. }] if *slot == spell)
    );
    let pt = play.object(source).pt.unwrap();
    assert_eq!((pt.power, pt.toughness), (2, 3));
    assert!(
        play.decision()
            .candidates
            .iter()
            .any(|c| matches!(c.option, Candidate::Cast { .. }))
    );
}

/// A creature that returns before its trigger resolves is a new permanent
/// (CR 400.7). Neither player should see a bonus on that permanent.
#[test]
fn prowess_does_not_grow_a_returned_source() {
    use vellum_cards::names::{FLICKER_OF_FATE, MONASTERY_SWIFTSPEAR};
    use vellum_scenario::prelude::{Resolve, THEM};

    const SCENE: Scenario = Scenario::new("A creature leaves before prowess resolves")
        .battlefield(P0, &[MONASTERY_SWIFTSPEAR])
        .hand(P0, &[MANA_CRYPT])
        .battlefield(P1, &[PLAINS; 2])
        .hand(P1, &[FLICKER_OF_FATE])
        .actions(&[
            ME.casts(MANA_CRYPT),
            // Swiftspear is the only legal target.
            THEM.casts(FLICKER_OF_FATE),
            Resolve,
            Resolve,
            ME.pt(MONASTERY_SWIFTSPEAR, 1, 2),
        ]);
    let recorded = common::scripts(&SCENE);
    for seat in 0..2 {
        let script: String = recorded.iter().map(|both| both[seat].as_str()).collect();
        assert!(script.contains("stack>gone resolve"), "{script}");
        assert!(
            !script.contains("(Monastery Swiftspear) pt 2/3"),
            "{script}"
        );
    }
}

/// The steps of `script` that begin or end an arrow.
fn arrows(script: &str) -> Vec<&str> {
    script.lines().filter(|l| l.contains("point ")).collect()
}

/// A cast's costs in the order they are paid, and the spell on the stack throughout: the card
/// flies to the stack, its lands tap and their mana streaks into it, and only then do the
/// cards exiled for it leave the graveyard, together: the engine moves one cost's cards in
/// one group after the last is chosen (CR 601.2h). No step takes the spell off the stack.
/// A session sends the whole cast as one view when nothing is asked on the way, so the
/// scenario's three views of it (the cast, the payment, the cards chosen) are joined here.
#[test]
fn a_costs_mana_is_paid_before_its_cards_leave() {
    let views = views_heard(OCULUS_EXILES_SIX_CARDS, |_, _, _| {});
    for (seat, who) in ["you", "opponent"].into_iter().enumerate() {
        let mut screen = Screen::default();
        let (first, heard) = &views[0][seat];
        screen.script(first, heard);
        let (mut cast, mut heard) = views[3][seat].clone();
        let joined = || views[1..=3].iter().map(|seats| &seats[seat]);
        cast.events = joined().flat_map(|(view, _)| view.events.clone()).collect();
        heard.causes = joined().flat_map(|(_, h)| h.causes.clone()).collect();
        heard.together = joined().flat_map(|(_, h)| h.together.clone()).collect();
        let script = screen.script(&cast, &heard).to_string();
        assert_eq!(
            script,
            text(&[
                format!("fly #1 (Abhorrent Oculus) hand>stack cast <- {who}"),
                format!("tap #0 (Island) <- {who}"),
                format!("& tap #6 (Island) <- {who}"),
                format!("& tap #9 (Island) <- {who}"),
                "& streak #0 > #1 blue 1 <- #0".to_owned(),
                "& streak #6 > #1 blue 1 <- #6".to_owned(),
                "& streak #9 > #1 blue 1 <- #9".to_owned(),
                format!("fly #5 (Counterspell) graveyard>exile exile <- {who}"),
                format!("& fly #2 (Jace, the Mind Sculptor) graveyard>exile exile <- {who}"),
                format!("& fly #3 (Oust) graveyard>exile exile <- {who}"),
                format!("& fly #11 (Portable Hole) graveyard>exile exile <- {who}"),
                format!("& fly #8 (Sink into Stupor) graveyard>exile exile <- {who}"),
                format!("& fly #7 (Timetwister) graveyard>exile exile <- {who}"),
            ]),
            "seat {seat}"
        );
        assert!(
            matches!(
                cast.stack.as_slice(),
                [StackItem::Spell {
                    slot: ObjectId(1),
                    ..
                }]
            ),
            "the spell is on the stack as its costs are paid"
        );
    }
}

/// Mana paid while a spell resolves ("unless its controller pays {1}") streaks into the spell
/// that asked for it, whose arrow then ends and which only then leaves the stack.
#[test]
fn mana_paid_as_a_spell_resolves_streaks_into_it_before_it_leaves() {
    let [first, second] = script(TITHE_PAYMENT, 3);
    // The payer taps the land, and its mana is the land's own ability's.
    let paid = |who: &str| {
        text(&[
            format!("tap #6 (Plains) <- {who}"),
            "& streak #6 > #258 white 1 <- #6".to_owned(),
            "-point hostile-target #258 > #2".to_owned(),
            "vanish #258 (Mana Tithe) stack>graveyard resolve <- #258".to_owned(),
            "fly #2 (Jace, the Mind Sculptor) stack>battlefield resolve <- #2".to_owned(),
        ])
    };
    assert_eq!(first, paid("you"));
    assert_eq!(second, paid("opponent"));
}

/// Two triggered abilities of one permanent are two things on the stage, each with its own
/// number and its own stack item, which says which of the card's abilities it is: the stage
/// draws an ability's text from its item (`ui/src/stage/Faces.tsx`), so neither can show the
/// other's. The first has resolved and gone before the second emerges.
#[test]
fn two_abilities_of_one_source_each_emerge_as_their_own() {
    let all = views(STAFF, |_, _, _| {});
    for seat in 0..2 {
        let emerged: Vec<(u32, Option<ObjectId>, u8, u8)> = (all[..=3].iter())
            .flat_map(|seats| {
                seats[seat]
                    .script
                    .iter()
                    .flat_map(|s| s.beats.iter().flatten())
            })
            .filter_map(|step| match &step.act {
                Act::Emerge {
                    id,
                    item:
                        StackItem::Ability {
                            source,
                            ability,
                            nth,
                            ..
                        },
                    ..
                } => Some((*id, *source, *ability, *nth)),
                _ => None,
            })
            .collect();
        // "When this artifact enters, create a 1/1 white Spirit creature token with flying."
        // and then "Whenever you create one or more creature tokens, put a story counter on
        // this artifact.": the card's first and second abilities, and of its triggered ones.
        assert_eq!(
            emerged,
            [(1, Some(ObjectId(2)), 0, 0), (2, Some(ObjectId(2)), 1, 1)],
            "seat {seat}"
        );
        let who = ["you", "opponent"][seat];
        assert_eq!(
            written(&all[3][seat]),
            text(&[
                "appear #512 (Spirit Token) nowhere>battlefield created <- a1".to_owned(),
                "-point source a1 > #2".to_owned(),
                "vanish a1 stack>gone resolve <- a1".to_owned(),
                format!("emerge a2 (Staff of the Storyteller, triggered) {who} from #2 <- {who}"),
                "& +point source a2 > #2".to_owned(),
            ])
        );
    }
}

/// P0 casts a Mana Crypt, P1 answers it with Mana Tithe, and P0 holds a Counterspell.
const TITHED: Scenario = Scenario::new("stack targets")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[MANA_CRYPT, COUNTERSPELL])
    .permanents(P0, &[Permanent::new(ISLAND), Permanent::new(ISLAND)])
    .hand(P1, &[MANA_TITHE])
    .permanents(P1, &[Permanent::new(PLAINS)])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// A spell being cast, on the stack and waiting for its target, draws no arrow yet and ends
/// none: the arrow of the spell under it, begun when that was cast, is still drawn, as Arena
/// holds the card apart from the stack until its targets are chosen. Its own begins once its
/// target is chosen, and the arrow under it ends then.
#[test]
fn a_spell_waiting_on_its_target_keeps_the_arrow_under_it() {
    let mut play = Play::against(&TITHED, Some(Box::new(Casts)));
    let crypt = play.named(MANA_CRYPT, ZoneName::Hand, Side::YOU)[0];
    let counterspell = play.named(COUNTERSPELL, ZoneName::Hand, Side::YOU)[0];
    let cast = |slot: ObjectId| move |c: &Candidate| matches!(c, Candidate::Cast { slot: s, .. } if *s == slot);
    let answered = played(&mut play, cast(crypt));
    let tithe = play.named(MANA_TITHE, ZoneName::Stack, Side::OPPONENT)[0];
    let aimed = format!("point hostile-target #{tithe} > #{crypt}");
    assert_eq!(arrows(&answered), [format!("& +{aimed}")]);
    // Counterspell goes on the stack over the two, and asks for its target.
    assert_eq!(
        played(&mut play, cast(counterspell)),
        format!("fly #{counterspell} (Counterspell) hand>stack cast <- you\n"),
    );
    assert!(play.decision().prompt.is(Purpose::Target));
    let chosen = played(&mut play, |c| *c == Candidate::Object { slot: tithe });
    // Its own arrow begins with its target, and the one under it ends then: only the top
    // item on the stack draws its target arrows.
    assert_eq!(
        arrows(&chosen)[..2],
        [
            format!("& -{aimed}"),
            format!("& +point hostile-target #{counterspell} > #{tithe}"),
        ]
    );
}

/// P0's Jace, Wielder of Mysteries, whose +1 targets a player.
const JACE: Scenario = Scenario::new("a player targeted")
    .at(3, P0, TurnStep::PrecombatMain)
    .permanents(P0, &[Permanent::new(JACE_WIELDER_OF_MYSTERIES)])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// An ability aimed at its own controller draws a friendly line to that player, and one aimed
/// at the other player a hostile one (UI Conventions, exception 4: by relationship).
#[test]
fn an_ability_aimed_at_its_own_controller_draws_a_friendly_line() {
    for (player, line) in [
        (Side::YOU, "& +point friendly-target a1 > you"),
        (Side::OPPONENT, "& +point hostile-target a1 > opponent"),
    ] {
        let mut play = Play::scenario(&JACE);
        played(&mut play, |c| {
            matches!(c, Candidate::Activate { ability: 1, .. })
        });
        let script = played(&mut play, |c| *c == Candidate::Player { player });
        assert_eq!(arrows(&script)[0], line, "{script}");
    }
}

/// Two equipped attackers that die in one combat damage step leave the battlefield in one
/// beat, and each Equipment flies back to its controller's row in that beat, after its host's
/// death. The script reads each return from the attachments as they were before the step, so
/// neither return comes before its host dies, and neither is lost when both hosts die together.
#[test]
fn equipment_returns_after_each_host_dies_in_one_damage_step() {
    let [first, second] = script(TWO_EQUIPPED_CREATURES_DIE, 14);
    let moves = |script: &str| -> Vec<String> {
        script
            .lines()
            .filter(|line| line.contains("vanish ") || line.contains("fly "))
            .map(str::to_owned)
            .collect()
    };
    let lines = |who: &str| {
        vec![
            "vanish #1 (Wetland Sambar) battlefield>graveyard stateBased".to_owned(),
            "& vanish #5 (Grizzly Bears) battlefield>graveyard stateBased".to_owned(),
            "& vanish #258 (Geist of the Moors) battlefield>graveyard stateBased".to_owned(),
            "& vanish #257 (Watchwolf) battlefield>graveyard stateBased".to_owned(),
            format!("& fly #0 (Lightning Greaves) battlefield>battlefield {who} effect"),
            format!("& fly #3 (Leonin Scimitar) battlefield>battlefield {who} effect"),
        ]
    };
    assert_eq!(moves(&first), lines("you"), "{first}");
    assert_eq!(moves(&second), lines("opponent"), "{second}");
}

/// P0 casts Gemrazer for its mutate cost onto a Blood Artist and puts it on top; its trigger
/// destroys P1's Leonin Scimitar.
const MUTATES: Scenario = Scenario::new("a creature mutates before its trigger goes on the stack")
    .battlefield(P0, &[FOREST, FOREST, FOREST, BLOOD_ARTIST])
    .hand(P0, &[GEMRAZER])
    .battlefield(P1, &[LEONIN_SCIMITAR])
    .library(P1, &[ISLAND])
    .actions(&[
        Action::Cast {
            player: P0,
            card: GEMRAZER,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        Action::Resolve,
        ME.yes(),
        Action::Resolve,
    ]);

/// The creature merges, and shows its new power and toughness, before the ability that triggers
/// on it goes on the stack (Arena, `rjPyWNcNT_Y` 37:05.0): a player reads the ability of a
/// creature they have just seen mutate.
#[test]
fn a_mutating_creature_merges_before_its_trigger_goes_on_the_stack() {
    for script in script(&MUTATES, 3) {
        let at = |step: &str| {
            script
                .find(step)
                .unwrap_or_else(|| panic!("no {step} in {script}"))
        };
        let merges = at("stack>merged");
        let grows = at("(Gemrazer) pt 4/4");
        let triggers = at("emerge a1");
        assert!(merges < grows && grows < triggers, "{script}");
    }
}

/// Casts `card` from P0's hand for its mutate cost, its first option.
const fn mutates(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// P0 puts Otrimi and then Mindleecher over a Grizzly Bears, and P1 destroys the merged creature.
const THREE_CARDS_MERGE: Scenario = Scenario::new("a merged creature of three cards dies")
    .battlefield(
        P0,
        &[
            GRIZZLY_BEARS,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            FOREST,
            ISLAND,
        ],
    )
    .hand(P0, &[OTRIMI_THE_EVER_PLAYFUL, MINDLEECHER])
    .battlefield(P1, &[PLAINS, PLAINS])
    .hand(P1, &[GET_LOST])
    .library(P1, &[ISLAND, ISLAND])
    .actions(&[
        mutates(OTRIMI_THE_EVER_PLAYFUL),
        Action::Resolve,
        ME.yes(),
        mutates(MINDLEECHER),
        Action::Resolve,
        ME.yes(),
        Action::Resolve,
        ME.passes(),
        THEM.casts(GET_LOST),
        ME.picks(GRIZZLY_BEARS),
        ME.picks(OTRIMI_THE_EVER_PLAYFUL),
    ]);

/// Each seat's first script that contains `wanted`.
fn scripts_with(scenario: &Scenario, wanted: &str) -> [String; 2] {
    let views = views(scenario, |_, _, _| {});
    [0, 1].map(|seat: usize| {
        (views.iter().map(|seats| written(&seats[seat])))
            .find(|script| script.contains(wanted))
            .unwrap_or_else(|| panic!("no {wanted}"))
    })
}

/// When a third card merges on top, the cards under it are the two that were there. The slot
/// that showed the lowest card shows the one that was on top, before the new card's trigger
/// goes on the stack, so neither player sees two of the lowest card.
#[test]
fn a_third_merged_card_leaves_each_card_under_it_shown_once() {
    for script in scripts_with(&THREE_CARDS_MERGE, "(Mindleecher) pt 5/5") {
        let at = |step: &str| {
            script
                .find(step)
                .unwrap_or_else(|| panic!("no {step} in {script}"))
        };
        let merges = at("(Grizzly Bears) stack>merged");
        let under = at("& set #1 (Otrimi, the Ever-Playful) merged");
        assert!(merges < under && under < at("emerge a1"), "{script}");
    }
}

/// Every card of a merged creature leaves with it, in the beat in which it dies ([CR 731.3]):
/// "If a merged permanent leaves the battlefield, one permanent leaves the battlefield and each
/// of the individual components are put into the appropriate zone." The cards under the top one go
/// first, because the table shows them only where that one lies.
///
/// [CR 731.3]: https://yawgatog.com/resources/magic-rules/#R7313
#[test]
fn the_cards_of_a_merged_creature_leave_in_the_beat_it_dies() {
    for script in scripts_with(&THREE_CARDS_MERGE, "battlefield>graveyard") {
        let left: Vec<&str> = (script.lines())
            .filter(|line| line.contains(">graveyard") && line.contains(" destroy "))
            .collect();
        assert_eq!(
            left,
            [
                "vanish #1 (Otrimi, the Ever-Playful) merged>graveyard destroy <- #260",
                "& vanish #7 (Mindleecher) merged>graveyard destroy <- #260",
                "& vanish #3 (Grizzly Bears) battlefield>graveyard @0 destroy <- #260",
            ],
            "{script}"
        );
    }
}

/// A shared beat alone does not synchronize the badges. The energy streak
/// delays every step after it, so no counter in the group can precede it.
#[test]
fn proliferate_shows_all_counters_when_energy_arrives() {
    use vellum_cards::names::{CONTROL_MAGIC, GRIZZLY_BEARS, STEADY_PROGRESS};
    use vellum_engine::DecisionKind;
    use vellum_engine::state::CounterKind::{Energy, PlusOne};
    use vellum_scenario::prelude::{Resolve, THEM};
    use vellum_scenario::{Counters, Pick};
    use vellum_session::script::{Stream, Tally};

    const SCENE: Scenario = Scenario::new("Proliferate on a stolen creature and its owner")
        .hand(P0, &[CONTROL_MAGIC, STEADY_PROGRESS])
        .battlefield(P0, &[ISLAND; 7])
        .library(P0, &[ISLAND; 2])
        .permanents(P1, &[Permanent::new(GRIZZLY_BEARS).counters(PlusOne, 1)])
        .player_counters(
            P1,
            &[Counters {
                kind: Energy,
                count: 1,
            }],
        )
        .actions(&[
            ME.casts(CONTROL_MAGIC),
            Resolve,
            ME.controls(GRIZZLY_BEARS, 1),
            ME.casts(STEADY_PROGRESS),
            Resolve,
            ME.picks_up_to(GRIZZLY_BEARS),
            ME.answers(DecisionKind::ChooseUpTo, Pick::Player { player: P1 }),
            ME.counters(GRIZZLY_BEARS, PlusOne, 2),
            THEM.player_counters(Energy, 2),
        ]);
    let frames = views(&SCENE, |_, _, _| {});
    for seat in 0..2 {
        let mut beats = frames
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| &script.beats);
        let energy = |step: &vellum_session::script::Step| {
            matches!(
                step.act,
                Act::Streak {
                    stream: Stream::Energy,
                    ..
                }
            )
        };
        let beat = beats
            .find(|beat| beat.iter().any(energy))
            .expect("the player gains energy");
        let changes = beat.iter().skip_while(|step| !energy(step)).skip(1);
        // One update for the creature and one for its owner.
        let count = changes
            .take_while(|step| {
                matches!(
                    step.act,
                    Act::Count {
                        tally: Tally::Counters { .. } | Tally::PlayerCounters { .. }
                    }
                )
            })
            .count();
        assert_eq!(count, 2, "seat {seat}");
    }
}
