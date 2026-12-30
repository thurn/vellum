//! The layout checks cannot tell which of two creatures a shield belongs to, what remains
//! after a hit, or whether a damage streak went to the right permanent.

use crate::common::{english, views};
use vellum_cards::{library, names, props::Prop};
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, advance_to};
use vellum_session::protocol::{PlayerView, Side, TargetRef};
use vellum_session::script::{Act, Stream, Subject};

fn play(card: &str, title: &str) -> Vec<[PlayerView; 2]> {
    let scenario = library::by_card()
        .filter(|&(name, _)| name == card)
        .flat_map(|(_, scenarios)| scenarios)
        .find(|scenario| scenario.name.contains(title))
        .expect("the card has the scenario");
    views(scenario, |_, _, _| {})
}

#[test]
fn a_token_and_its_protector_show_only_the_amount_left() {
    let frames = play(names::HAZDUHR_THE_ABBOT, "token");
    for seat in [0, 1] {
        let mut amounts = Vec::new();
        for view in frames.iter().map(|pair| &pair[seat]) {
            let Some(effect) = view.damage_effects.first() else {
                assert!(view.objects.iter().all(|o| !o.shielded));
                continue;
            };
            let marked: Vec<_> = view.objects.iter().filter(|o| o.shielded).collect();
            assert_eq!(marked.len(), 2);
            let token = marked.iter().find(|o| o.token).unwrap();
            let guard = marked.iter().find(|o| !o.token).unwrap();
            assert_eq!(effect.source, Some(guard.slot));
            assert_eq!(
                effect.protected,
                Some(TargetRef::Object { slot: token.slot })
            );
            let line = english(&effect.line);
            assert!(
                line.contains(names::HAZDUHR_THE_ABBOT) && line.contains("Soldier"),
                "{line}"
            );
            let remaining = 4 - guard.damage;
            assert!(line.contains(&format!("next {remaining} damage")), "{line}");
            amounts.push(remaining);
        }
        amounts.dedup();
        assert_eq!(amounts, [4, 1]);
    }
}

#[test]
fn two_shields_split_one_spell_between_the_actual_recipients() {
    let frames = play(names::DAUGHTER_OF_AUTUMN, "activated twice");
    for seat in [0, 1] {
        let waiting = frames
            .iter()
            .map(|pair| &pair[seat])
            .find(|view| view.damage_effects.len() == 2)
            .unwrap();
        let slot = |name| {
            waiting
                .objects
                .iter()
                .find(|o| o.name.as_deref() == Some(name))
                .unwrap()
                .slot
        };
        let guard = slot(names::DAUGHTER_OF_AUTUMN);
        let lions = slot(names::SAVANNAH_LIONS);
        assert_eq!(waiting.objects.iter().filter(|o| o.shielded).count(), 2);
        let mut hits = [0, 0];
        for view in frames.iter().map(|pair| &pair[seat]) {
            for step in view.script.as_ref().unwrap().beats.iter().flatten() {
                if let Act::Streak {
                    stream: Stream::Damage,
                    to,
                    amount,
                    ..
                } = step.act
                {
                    if to == (Subject::Object { slot: guard }) {
                        hits[0] += amount;
                    } else {
                        assert_eq!(to, Subject::Object { slot: lions });
                        hits[1] += amount;
                    }
                }
            }
        }
        assert_eq!(hits, [2, 1]);
        let end = &frames.last().unwrap()[seat];
        assert!(end.damage_effects.is_empty());
        assert!(end.objects.iter().all(|o| !o.shielded));
    }
}

#[test]
fn the_caster_keeps_the_granted_ability_after_theft() {
    let frames = play(names::MARTYRDOM, "stolen");
    for (seat, player) in [Side::YOU, Side::OPPONENT].into_iter().enumerate() {
        let view = frames
            .iter()
            .map(|pair| &pair[seat])
            .find(|v| !v.damage_effects.is_empty())
            .unwrap();
        let marked: Vec<_> = view.objects.iter().filter(|o| o.shielded).collect();
        assert_eq!(marked.len(), 1);
        assert_eq!(marked[0].name.as_deref(), Some(names::GRIZZLY_BEARS));
        assert_ne!(marked[0].controller, player);
        let effect = &view.damage_effects[0];
        assert_eq!(effect.protected, Some(TargetRef::Player { player }));
        assert!(english(&effect.line).contains(names::MARTYRDOM));
    }
}

#[test]
fn both_attackers_strike_their_actual_recipients() {
    let frames = play(names::SHIMIAN_NIGHT_STALKER, "one attacker");
    for seat in [0, 1] {
        let view = frames
            .iter()
            .map(|pair| &pair[seat])
            .find(|v| !v.damage_effects.is_empty())
            .unwrap();
        let marked: Vec<_> = view.objects.iter().filter(|o| o.shielded).collect();
        assert_eq!(marked.len(), 1);
        assert_eq!(
            marked[0].name.as_deref(),
            Some(names::SHIMIAN_NIGHT_STALKER)
        );
        let line = english(&view.damage_effects[0].line);
        assert!(
            line.contains(names::GRIZZLY_BEARS) && line.contains(names::SHIMIAN_NIGHT_STALKER),
            "{line}"
        );
        let mut hits = 0;
        for pair in &frames {
            for step in pair[seat].script.as_ref().unwrap().beats.iter().flatten() {
                if let Act::Strike { source, to, .. } = step.act {
                    let attacker = view.objects.iter().find(|o| o.slot == source).unwrap();
                    let target = if attacker.name.as_deref() == Some(names::GRIZZLY_BEARS) {
                        Subject::Object {
                            slot: marked[0].slot,
                        }
                    } else {
                        Subject::Player {
                            player: [Side::YOU, Side::OPPONENT][seat],
                        }
                    };
                    assert_eq!(to, target);
                    hits += 1;
                }
            }
        }
        assert_eq!(hits, 2);
    }
}

#[test]
fn the_untapped_attacker_and_the_land_keep_the_combat_shield() {
    const MAZE: &str = names::MAZE_OF_ITH;
    const COMBAT: Scenario = Scenario::new("only the activated land marks the attacker")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[MAZE, MAZE])
        .battlefield(
            P1,
            &[
                Prop::GreenCreature,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P1, &[Prop::FlashCreature])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(Prop::GreenCreature),
            THEM.passes(),
            ME.activates(MAZE, 0),
            Resolve,
            THEM.tapped(Prop::GreenCreature, 0),
            THEM.attacking(Prop::GreenCreature, 1),
            advance_to(2, TurnStep::EndOfCombat),
            ME.life(20),
        ]);
    let frames = views(&COMBAT, |_, _, _| {});
    for view in frames.last().unwrap() {
        let marked: Vec<_> = view.objects.iter().filter(|o| o.shielded).collect();
        assert_eq!(marked.len(), 2);
        assert!(
            marked
                .iter()
                .any(|o| o.tapped && o.name.as_deref() == Some(MAZE))
        );
        assert!(marked.iter().any(|o| !o.tapped && o.combat.is_some()));
    }
}

#[test]
fn accepting_every_offer_leaves_all_four_creatures_unhurt() {
    let frames = play(names::BLOOD_OF_THE_MARTYR, "each creature");
    for (seat, view) in frames.last().unwrap().iter().enumerate() {
        assert!(view.objects.iter().all(|o| o.damage == 0));
        let mut total = 0;
        for pair in &frames {
            for step in pair[seat].script.as_ref().unwrap().beats.iter().flatten() {
                if let Act::Strike { to, amount, .. } = step.act {
                    assert_eq!(
                        to,
                        Subject::Player {
                            player: [Side::YOU, Side::OPPONENT][seat]
                        }
                    );
                    total += amount;
                }
            }
        }
        assert_eq!(total, 9);
    }
}
