//! The choice of a backup target and the changes both seats see when the ability resolves.

use crate::common::{english, views};
use crate::play::Play;
use vellum_cards::names::{
    ADELINE_RESPLENDENT_CATHAR, DELVER_OF_SECRETS, DRYAD_ARBOR, GRIZZLY_BEARS, GUARDIAN_SCALELORD,
    INSECTILE_ABERRATION, ISLAND, PLAINS, UNSUMMON,
};
use vellum_cards::tokens::HUMAN_TOKEN;
use vellum_scenario::Permanent;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, advance_to};
use vellum_session::prompt::Purpose;
use vellum_session::protocol::{Candidate, Kind, Side, StackItem, ZoneName};

#[test]
fn backup_requires_a_creature_and_accepts_each_one() {
    const SCENE: Scenario = Scenario::new("Backup can target a creature on either side")
        .hand(P0, &[GUARDIAN_SCALELORD, GUARDIAN_SCALELORD])
        .battlefield(P0, &[PLAINS; 5])
        .permanents(
            P0,
            &[
                Permanent::token(HUMAN_TOKEN),
                Permanent::new(DELVER_OF_SECRETS).transformed(),
            ],
        )
        .battlefield(P1, &[DRYAD_ARBOR, GRIZZLY_BEARS])
        .library(P0, &[PLAINS, PLAINS, ADELINE_RESPLENDENT_CATHAR])
        .library(P1, &[ISLAND; 4]);

    let targets = [
        (GUARDIAN_SCALELORD, Side::YOU),
        (HUMAN_TOKEN, Side::YOU),
        (INSECTILE_ABERRATION, Side::YOU),
        (DRYAD_ARBOR, Side::OPPONENT),
        (GRIZZLY_BEARS, Side::OPPONENT),
    ];
    for (name, side) in targets {
        let mut play = Play::scenario(&SCENE);
        play.choose(|c| matches!(c, Candidate::Cast { .. }));
        while play.decision().kind == Kind::Priority {
            play.choose(|c| *c == Candidate::Pass);
        }
        let decision = play.decision();
        assert!(decision.prompt.is(Purpose::Target));
        assert_eq!(english(&decision.prompt.title), "Target a creature.");
        assert!(decision.prompt.buttons.iter().all(|b| !b.enabled));
        assert_eq!(decision.candidates.len(), targets.len());
        assert!(matches!(
            play.view.stack.last(),
            Some(StackItem::Ability { text: None, .. })
        ));
        let slot = play.named(name, ZoneName::Battlefield, side)[0];
        assert!(play.on(slot).is_none(), "{name}");
        let recipient = play.object(slot);
        assert_eq!(recipient.counters[0].count, 1, "{name}");
        assert_eq!(
            recipient.granted.is_empty(),
            name == GUARDIAN_SCALELORD,
            "{name}"
        );
    }
}

#[test]
fn both_seats_see_backup_survive_its_source_but_lose_its_target() {
    use vellum_cards::names::CONTROL_MAGIC;

    const SCENE: Scenario = Scenario::new("Unsummon in response to backup on a stolen creature")
        .hand(P0, &[CONTROL_MAGIC, GUARDIAN_SCALELORD])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P1, &[UNSUMMON])
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND]);

    const fn bounce(card: &'static str) -> [vellum_scenario::Action; 9] {
        [
            ME.casts(CONTROL_MAGIC),
            Resolve,
            ME.casts(GUARDIAN_SCALELORD),
            Resolve,
            ME.targets(GRIZZLY_BEARS),
            THEM.casts(UNSUMMON),
            THEM.targets(card),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
        ]
    }

    const SOURCE: Scenario = SCENE.actions(&bounce(GUARDIAN_SCALELORD));
    const TARGET: Scenario = SCENE.actions(&bounce(GRIZZLY_BEARS));
    for (returned, scene) in [(GUARDIAN_SCALELORD, SOURCE), (GRIZZLY_BEARS, TARGET)] {
        let frames = views(&scene, |_, _, _| {});
        for view in frames.last().unwrap() {
            assert!(view.stack.is_empty());
            assert!(!view.objects.iter().any(|o| {
                o.zone == ZoneName::Battlefield && o.name.as_deref() == Some(returned)
            }));
            let bears = view.objects.iter().find(|o| {
                o.name.as_deref() == Some(GRIZZLY_BEARS) && o.zone == ZoneName::Battlefield
            });
            if returned == GRIZZLY_BEARS {
                assert!(view.objects.iter().all(|o| o.counters.is_empty()));
            } else {
                let bears = bears.unwrap();
                assert_ne!(bears.controller, bears.owner);
                assert_eq!(bears.counters[0].count, 1);
                assert_eq!(
                    bears.granted,
                    [
                        "Flying",
                        "Whenever this creature attacks, return target nonland permanent card \
                         with mana value X or less from your graveyard to the battlefield, where \
                         X is this creature's power.",
                    ]
                );
            }
        }
    }
}

#[test]
fn both_seats_follow_the_copy_then_the_original_then_the_next_backup() {
    use vellum_cards::names::MIRROR_SHIELD_HOPLITE;
    use vellum_session::protocol::Counter;
    use vellum_session::script::{Act, Arrow, Span, Subject, Tally};

    const SCENE: Scenario =
        Scenario::new("Copy the first backup and target the same creature again")
            .hand(P0, &[GUARDIAN_SCALELORD, GUARDIAN_SCALELORD])
            .battlefield(P0, &[PLAINS; 10])
            .permanents(
                P0,
                &[
                    Permanent::new(MIRROR_SHIELD_HOPLITE),
                    Permanent::new(GRIZZLY_BEARS),
                ],
            )
            .actions(&[
                ME.casts(GUARDIAN_SCALELORD),
                Resolve,
                ME.targets(GRIZZLY_BEARS),
                Resolve,
                ME.targets(GRIZZLY_BEARS),
                Resolve,
                Resolve,
                ME.casts(GUARDIAN_SCALELORD),
                Resolve,
                ME.targets(GRIZZLY_BEARS),
                Resolve,
            ]);

    let frames = views(&SCENE, |_, _, _| {});
    for seat in [0, 1] {
        let mut announced = false;
        for item in frames.iter().flat_map(|pair| &pair[seat].stack) {
            if let StackItem::Ability {
                name,
                text,
                targets,
                ..
            } = item
                && name == GUARDIAN_SCALELORD
                && !targets.is_empty()
            {
                assert_eq!(text.as_deref(), Some("Backup 1\n(Flying)"));
                announced = true;
            }
        }
        assert!(announced);
        let bears = frames[0][seat]
            .objects
            .iter()
            .find(|o| o.name.as_deref() == Some(GRIZZLY_BEARS))
            .unwrap();
        let mut triggers = Vec::new();
        let mut arrows = Vec::new();
        let mut counts = Vec::new();
        for step in frames
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
        {
            match &step.act {
                Act::Emerge {
                    id,
                    item: StackItem::Ability { name, .. },
                    ..
                } if name == GUARDIAN_SCALELORD => triggers.push(*id),
                Act::Point {
                    span: Span::Begin,
                    arrow: Arrow::FriendlyTarget,
                    from: Subject::Ability { id },
                    to: Subject::Object { slot },
                    ..
                } if *slot == bears.slot => arrows.push(*id),
                Act::Count {
                    tally:
                        Tally::Counters {
                            counter: Counter::PlusOne,
                            object,
                            ..
                        },
                } => {
                    assert_eq!(object.slot, bears.slot);
                    counts.push(object.counters[0].count);
                }
                _ => {}
            }
        }
        // Only the top ability shows its target. The first arrow returns after the copy resolves.
        let [first, copy, next] = triggers[..] else {
            panic!("Expected three backup triggers, got {triggers:?}");
        };
        assert_eq!(arrows, [first, copy, first, next]);
        assert_eq!(counts, [1, 2, 3]);
    }
}
