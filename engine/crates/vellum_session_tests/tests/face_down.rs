//! What a face-down permanent shows each player (architecture §13): to both a 2/2 creature with
//! no name (CR 708.2a), and to its controller alone the card it is
//! ([CR 708.5](https://yawgatog.com/resources/magic-rules/#R7085)): "At any time, you may look
//! at a face-down spell you control on the stack or a face-down permanent you control ... You
//! can't look at face-down cards in any other zone or face-down spells or permanents controlled
//! by another player."

use crate::common::fixtures::{
    COPY_FACE_DOWN_PERMANENT, FOOTAGE_SEES_A_MANIFEST, OCULUS_MANIFESTS_DREAD,
};
use vellum_card::{DecisionKind, TurnStep};
use vellum_cards::{CARDS, names, props};
use vellum_engine::rng::SplitMix64;
use vellum_engine::{Observation, Seat, SlotId, Zone, ZoneKey};
use vellum_scenario::Pick;
use vellum_scenario::prelude::Player;
use vellum_scenario::prelude::{ME, Resolve, THEM};
use vellum_scenario::{P0, Scenario};
use vellum_session::StopsSetting;
use vellum_session::protocol::{
    CardType, Facing, Moment, ObjectId, ObjectView, PowerToughness, Side, player_view,
};

/// The face-down permanent each player sees once Abhorrent Oculus has manifested
/// `props::VANILLA`, as player 0 (its controller) and player 1.
fn seen() -> [ObjectView; 2] {
    seen_in(OCULUS_MANIFESTS_DREAD)
}

/// The face-down permanent player 0 and player 1 see at the last decision of `scenario`.
fn seen_in(scenario: &Scenario) -> [ObjectView; 2] {
    let mut seen = None;
    vellum_scenario::visit(&CARDS, scenario, |t, s, _| {
        let view = |viewer| {
            let v = player_view(
                t,
                Observation::new(s, viewer),
                Moment::Thinking {
                    resolving: None,
                    decision: None,
                },
                StopsSetting::SMART,
                &[],
            );
            v.objects.into_iter().find(|o| o.facing == Facing::Down)
        };
        if let (Some(mine), Some(theirs)) = (view(Seat::P0), view(Seat::P1)) {
            seen = Some([mine, theirs]);
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    seen.expect("a face-down permanent")
}

#[test]
fn a_face_down_permanent_is_a_nameless_two_two_to_its_opponent() {
    let [mine, theirs] = seen();
    let two_two = Some(PowerToughness {
        power: 2,
        toughness: 2,
    });
    assert_eq!(mine.slot, theirs.slot);
    assert_eq!(mine.name.as_deref(), Some(props::VANILLA.card));
    assert_eq!(theirs.name, None);
    assert_eq!(theirs.controller, Side::OPPONENT);
    for o in [&mine, &theirs] {
        assert_eq!(o.pt, two_two);
        assert_eq!(o.types, [CardType::Creature]);
    }
}

const TEZZERET_PUTS_A_CARD_DOWN: &Scenario = &Scenario::new("Tezzeret puts a card face down")
    .permanents(
        vellum_scenario::P0,
        &[
            vellum_scenario::Permanent::new(names::TEZZERET_CRUEL_MACHINIST)
                .counters(vellum_card::CounterKind::Loyalty, 7),
        ],
    )
    .hand(vellum_scenario::P0, &[props::VANILLA.card, names::ISLAND])
    .actions(&[
        ME.activates(names::TEZZERET_CRUEL_MACHINIST, 2),
        Resolve,
        ME.picks_up_to(props::VANILLA.card),
        ME.done_picking(),
        ME.face_down(props::VANILLA.card, 1),
        // A decision at which each player's view is read.
        ME.plays(names::ISLAND),
    ]);

/// The numbers a face-down permanent has instead of 2/2 are what its plaque is compared with, so
/// both players see an ordinary 5/5, and only its controller the card.
#[test]
fn a_card_tezzeret_put_face_down_is_a_nameless_five_five_artifact_to_the_opponent() {
    let [mine, theirs] = seen_in(TEZZERET_PUTS_A_CARD_DOWN);
    assert_eq!(mine.name.as_deref(), Some(props::VANILLA.card));
    assert_eq!(theirs.name, None);
    for o in [&mine, &theirs] {
        let (power, toughness) = (5, 5);
        assert_eq!(o.pt, Some(PowerToughness { power, toughness }));
        assert_eq!(o.copy_pt, Some([5, 5]));
        assert!(o.types.contains(&CardType::Artifact) && o.types.contains(&CardType::Creature));
        assert_eq!(o.types.len(), 2);
    }
}

const CONVERSION_ON_AN_OPPONENTS_CREATURE: &Scenario =
    &Scenario::new("Cyber Conversion turns the opponent's creature face down")
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(vellum_scenario::P1, &[props::VANILLA.card])
        .hand(P0, &[names::CYBER_CONVERSION, names::ISLAND])
        .actions(&[
            ME.casts(names::CYBER_CONVERSION),
            Resolve,
            // A decision at which each player's view is read.
            ME.plays(names::ISLAND),
        ]);

/// Both players are told what the effect made the permanent, beside its card's back.
#[test]
fn both_players_see_that_a_converted_creature_is_a_cyberman() {
    for o in seen_in(CONVERSION_ON_AN_OPPONENTS_CREATURE) {
        assert_eq!(o.controller == Side::YOU, o.owner == Side::YOU);
        assert_eq!(
            o.face_down_type.as_deref(),
            Some("Artifact Creature \u{2014} Cyberman")
        );
        assert!(o.types.contains(&CardType::Artifact) && o.types.contains(&CardType::Creature));
    }
}

const MAGAR_PUTS_A_BOLT_DOWN: &Scenario =
    &Scenario::new("Magar puts Lightning Bolt onto the battlefield face down")
        .battlefield(
            P0,
            &[
                names::MAGAR_OF_THE_MAGIC_STRINGS,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .graveyard(P0, &[names::LIGHTNING_BOLT])
        .hand(P0, &[names::ISLAND])
        .actions(&[
            ME.activates(names::MAGAR_OF_THE_MAGIC_STRINGS, 0),
            Resolve,
            // A decision at which each player's view is read.
            ME.plays(names::ISLAND),
        ]);

/// Both players are told the abilities that the effect listed for the permanent.
#[test]
fn both_players_read_the_abilities_that_magar_lists() {
    for o in seen_in(MAGAR_PUTS_A_BOLT_DOWN) {
        assert_eq!(o.copy_pt, Some([3, 3]));
        assert_eq!(
            o.face_down_rules.as_deref(),
            Some(
                "Whenever this creature deals combat damage to a player, you may create a copy of \
                 the card with the noted name. You may cast the copy without paying its mana \
                 cost.\nIf this creature would leave the battlefield, exile it instead of putting \
                 it anywhere else."
            )
        );
    }
}

/// Player 1 attacks player 2 with one of its two face-down creatures, player 2 blocks with a
/// face-down creature, and player 0 looks with Revealing Wind.
const WIND_LOOKS_AT_A_COMBAT: &Scenario = &Scenario::new("Revealing Wind looks at a combat")
    .seats(3)
    .at(1, vellum_scenario::P1, TurnStep::PrecombatMain)
    .permanents(
        vellum_scenario::P1,
        &[
            vellum_scenario::Permanent::new(props::VANILLA.card).manifested(),
            vellum_scenario::Permanent::new(props::GREEN_CREATURE.card).manifested(),
        ],
    )
    .permanents(
        vellum_scenario::P2,
        &[vellum_scenario::Permanent::new(names::SAVANNAH_LIONS).manifested()],
    )
    .battlefield(P0, &[names::FOREST; 6])
    // The second copy gives the caster a decision after the first resolves.
    .hand(P0, &[names::REVEALING_WIND, names::REVEALING_WIND])
    .actions(&[
        ME.passes(),
        ME.passes(),
        THEM.attacks_with(props::VANILLA.card),
        THEM.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: vellum_scenario::P2,
            },
        ),
        THEM.done_attacking(),
        ME.passes(),
        Player(vellum_scenario::P2).chooses(DecisionKind::Blocker, names::SAVANNAH_LIONS),
        ME.casts(names::REVEALING_WIND),
        Resolve,
        ME.yes(),
        // A decision at which each player's view is read.
        ME.passes(),
    ]);

/// The face-down names each of the three players sees at the last decision.
#[derive(Default)]
struct FaceDownNames(Option<[Vec<String>; 3]>);

impl vellum_scenario::DecisionVisitor for FaceDownNames {
    fn decision<L: vellum_engine::Layout>(
        &mut self,
        t: &vellum_engine::GameTable,
        s: &vellum_engine::State<L>,
        _: &vellum_engine::Decision<L>,
    ) {
        self.0 = Some([Seat::P0, Seat::P1, Seat::P2].map(|viewer| {
            let view = player_view(
                t,
                Observation::new(s, viewer),
                Moment::Thinking {
                    resolving: None,
                    decision: None,
                },
                StopsSetting::SMART,
                &[],
            );
            let mut names: Vec<String> = view
                .objects
                .iter()
                .filter(|o| o.facing == Facing::Down)
                .filter_map(|o| o.name.clone())
                .collect();
            names.sort();
            names
        }));
    }
}

/// Only the caster learns what the creatures in combat are
/// ([CR 708.5](https://yawgatog.com/resources/magic-rules/#R7085)): each other player sees only
/// their own, and the face-down creature out of combat stays unknown to the caster.
#[test]
fn revealing_wind_shows_only_its_caster_the_face_down_creatures_in_combat() {
    let mut seen = FaceDownNames::default();
    vellum_scenario::visit_with_layout(&CARDS, WIND_LOOKS_AT_A_COMBAT, &mut seen)
        .unwrap_or_else(|e| panic!("{e}"));
    let [caster, attacker, blocker] = seen.0.expect("a decision");
    let (vanilla, bears, lions) = (
        props::VANILLA.card,
        props::GREEN_CREATURE.card,
        names::SAVANNAH_LIONS,
    );
    let sorted = |mut names: Vec<&'static str>| {
        names.sort_unstable();
        names
    };
    assert_eq!(caster, sorted(vec![vanilla, lions]));
    assert_eq!(attacker, sorted(vec![vanilla, bears]));
    assert_eq!(blocker, [lions]);
}

/// Found Footage's controller sees what an opponent's face-down creature is, as they see their
/// own ([CR 708.5](https://yawgatog.com/resources/magic-rules/#R7085) forbids it otherwise), so
/// the preview shows its front. It is still a face-down 2/2.
#[test]
fn found_footage_shows_an_opponents_face_down_creature() {
    let [footage, controller] = seen_in(FOOTAGE_SEES_A_MANIFEST);
    for o in [&footage, &controller] {
        assert_eq!(o.name.as_deref(), Some(props::VANILLA.card));
        assert_eq!(o.facing, Facing::Down);
        let (power, toughness) = (2, 2);
        assert_eq!(o.pt, Some(PowerToughness { power, toughness }));
    }
    assert_eq!(footage.controller, Side::OPPONENT);
}

/// Fractured Identity's copy of the face-down creature is a face-up token, since being
/// face down is a status a copy doesn't copy
/// ([CR 707.2](https://yawgatog.com/resources/magic-rules/#R7072)), of the face-down values
/// ([CR 708.2](https://yawgatog.com/resources/magic-rules/#R7082)): "Any listed characteristics
/// are the copiable values of that object's characteristics." Both players see the same
/// nameless 2/2, and neither the state nor either view of it holds that creature's name.
#[test]
fn a_copy_of_a_face_down_permanent_is_a_face_up_nameless_two_two() {
    let scenario = COPY_FACE_DOWN_PERMANENT;
    let mut last = None;
    vellum_scenario::visit(&CARDS, scenario, |t, s, _| last = Some((t.clone(), *s)))
        .unwrap_or_else(|e| panic!("{e}"));
    let (t, s) = last.expect("a decision");
    let copy = s
        .battlefield()
        .iter()
        .copied()
        .find(|&slot| s.object(slot).is_token())
        .expect("the copy");
    let snapcaster = t.index_of(CARDS.get(props::VANILLA.card).unwrap()).unwrap();
    assert_eq!(
        s.copiable(copy).record(&t),
        (
            t.face_down_copy::<vellum_engine::Small>(),
            vellum_engine::card::FaceIx::FRONT
        )
    );
    assert_ne!(s.copiable(copy).record(&t).0, snapcaster);
    assert_eq!(s.card_behind(copy), None);
    for viewer in [Seat::P0, Seat::P1] {
        let obs = Observation::new(&s, viewer);
        assert_eq!(
            obs.card(copy),
            Some(t.face_down_copy::<vellum_engine::Small>()),
            "{viewer:?}"
        );
        let view = player_view(
            &t,
            obs,
            Moment::Thinking {
                resolving: None,
                decision: None,
            },
            StopsSetting::SMART,
            &[],
        );
        let o = view
            .objects
            .iter()
            .find(|o| o.slot == ObjectId(copy.num()))
            .expect("the copy's view");
        assert_eq!(o.zone, Zone::Battlefield.into());
        assert_eq!(o.facing, Facing::Up, "{viewer:?}");
        assert!(o.token);
        assert_eq!(o.name.as_deref(), Some(""), "{viewer:?}");
        assert_eq!(
            o.pt,
            Some(PowerToughness {
                power: 2,
                toughness: 2
            })
        );
        assert_eq!(o.types, [CardType::Creature]);
    }
}

#[test]
fn morphs_hide_the_card_on_the_stack_and_in_saved_targets() {
    use vellum_cards::names::{EXALTED_ANGEL, GATHAN_RAIDERS, LIGHTNING_BOLT, MOUNTAIN, PLAINS};
    use vellum_engine::card::{CastingOption, FaceIx};
    use vellum_engine::{Choice, DecisionKind, Opt, Replay, Scratch, Step, next};
    use vellum_scenario::prelude::{ME, Resolve, THEM};
    use vellum_scenario::{P0, P1, Scenario};
    use vellum_session::save::Chosen;

    const SCENARIO: Scenario = Scenario::new("The opponent targets the second face-down creature")
        .hand(P0, &[EXALTED_ANGEL, GATHAN_RAIDERS])
        .library(P0, &[GATHAN_RAIDERS, EXALTED_ANGEL, MOUNTAIN])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            ME.casts_face(EXALTED_ANGEL, FaceIx::DOWN),
            Resolve,
            ME.casts_face(GATHAN_RAIDERS, FaceIx::DOWN),
            Resolve,
            ME.passes(),
            THEM.casts(LIGHTNING_BOLT),
            THEM.targets(GATHAN_RAIDERS),
            ME.has(Zone::Graveyard, GATHAN_RAIDERS, 1),
        ]);
    let mut rng = SplitMix64::new(81);
    let mut stack_checks = 0;
    let mut recorded = None;
    vellum_scenario::visit(&CARDS, &SCENARIO, |t, s, d| {
        let obs = Observation::new(s, P1);
        for entry in obs.stack().iter().filter(|e| e.face().is_face_down()) {
            let slot = entry.spell().unwrap().slot;
            assert_eq!(obs.card(slot), None);
            assert_eq!(entry.card(), t.face_down_copy::<vellum_engine::Small>());
            assert_eq!(s.mana_value(t, slot), 0);
            assert_eq!(Observation::new(s, P0).card(slot), s.card_behind(slot));
            let det = obs.determinize(t, &mut rng);
            assert!(
                det.card_def(t, slot)
                    .unwrap()
                    .front()
                    .casting
                    .iter()
                    .any(|o| matches!(o, CastingOption::Morph(_)))
            );
            assert_eq!(Observation::new(&det, P1).stack(), obs.stack());
            stack_checks += 1;
        }
        if d.kind != DecisionKind::Target || d.player != P1 {
            return;
        }
        let down: Vec<_> = s
            .battlefield()
            .iter()
            .copied()
            .filter(|&slot| s.object(slot).face().is_face_down())
            .collect();
        assert_eq!(down.len(), 2);
        assert_hidden_face_down_permanents(t, obs);
        let targets: Vec<_> = (0..u16::try_from(d.len()).unwrap())
            .map(Choice)
            .filter_map(|choice| match d.candidates.option(choice) {
                Some(Opt::Object(slot)) if down.contains(&slot) => Some((choice, slot)),
                _ => None,
            })
            .collect();
        assert_eq!([targets[0].1, targets[1].1], down.as_slice());
        let chosen = targets[1].0;
        let saved = Chosen::new(t, s, d, chosen);
        let json = serde_json::to_string(&saved).unwrap();
        assert!(
            !json.contains(EXALTED_ANGEL) && !json.contains(GATHAN_RAIDERS),
            "{json}"
        );
        let mut det = obs.determinize(t, &mut rng);
        let Step::Decide(again) = next(&mut det, t, &mut Scratch::new(), &mut Replay) else {
            panic!("redealing must leave the target decision open");
        };
        assert_eq!(again, *d);
        recorded = Some((t.clone(), saved));
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(stack_checks >= 2);
    let (table, saved) = recorded.expect("the opponent targeted a face-down creature");
    assert_saved_face_down_target(&SCENARIO, &table, &saved);
}

/// A card cast face down through Illusionary Mask must be a creature card, which everyone
/// knows, so the search's determinization of the opponent's view deals only creature cards
/// into its slot, on the stack and on the battlefield, though most of the rest of its owner's
/// deck is not creatures.
#[test]
fn a_card_cast_face_down_through_a_mask_is_dealt_as_a_creature() {
    use vellum_cards::names::{ILLUSIONARY_MASK, LIGHTNING_BOLT, MOUNTAIN, PLAINS};
    use vellum_engine::DecisionKind;
    use vellum_engine::card::Types;
    use vellum_scenario::prelude::{ME, Resolve};
    use vellum_scenario::{P0, P1, Scenario};

    /// A 2/10 creature card for {2}{W}{W}.
    const INDOMITABLE_ANCIENTS: &str = "Indomitable Ancients";
    const SCENARIO: Scenario = Scenario::new("Illusionary Mask casts a creature face down")
        .battlefield(P0, &[ILLUSIONARY_MASK, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[INDOMITABLE_ANCIENTS])
        .library(
            P0,
            &[LIGHTNING_BOLT, MOUNTAIN, LIGHTNING_BOLT, MOUNTAIN, PLAINS],
        )
        .battlefield(P1, &[MOUNTAIN])
        .actions(&[
            ME.activates(ILLUSIONARY_MASK, 0),
            ME.x(4),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, INDOMITABLE_ANCIENTS),
            Resolve,
            ME.face_down(INDOMITABLE_ANCIENTS, 1),
            ME.passes(),
        ]);
    /// Deals the opponent's view of each face-down card at each decision.
    struct Deals {
        rng: SplitMix64,
        checked: [u32; 2],
    }
    impl vellum_scenario::DecisionVisitor for Deals {
        fn decision<L: vellum_engine::Layout>(
            &mut self,
            t: &vellum_engine::GameTable,
            s: &vellum_engine::State<L>,
            _: &vellum_engine::Decision<L>,
        ) {
            let obs = Observation::new(s, P1);
            let on_stack = s
                .stack()
                .iter()
                .filter(|e| e.face().is_face_down())
                .filter_map(vellum_engine::state::StackEntry::spell)
                .map(|spell| (0, spell.slot));
            let on_battlefield = s
                .battlefield()
                .iter()
                .filter(|&&slot| s.object(slot).face().is_face_down())
                .map(|&slot| (1, slot));
            for (zone, slot) in on_stack.chain(on_battlefield).collect::<Vec<_>>() {
                for _ in 0..16 {
                    let det = obs.determinize(t, &mut self.rng);
                    let card = det.card_def(t, slot).unwrap();
                    assert!(
                        card.front().types.intersects(Types::CREATURE),
                        "dealt {} face down",
                        card.name
                    );
                }
                self.checked[zone] += 1;
            }
        }
    }
    let mut deals = Deals {
        rng: SplitMix64::new(5),
        checked: [0; 2],
    };
    vellum_scenario::visit_with_layout(&CARDS, &SCENARIO, &mut deals)
        .unwrap_or_else(|e| panic!("{e}"));
    let checked = deals.checked;
    assert!(checked.iter().all(|&n| n > 0), "{checked:?}");
}

fn assert_saved_face_down_target(
    scenario: &vellum_scenario::Scenario,
    table: &vellum_engine::GameTable,
    saved: &vellum_session::save::Chosen,
) {
    use vellum_engine::state::{CastStep, Pending};
    use vellum_engine::{Opt, Replay, Scratch, Step, next};
    use vellum_scenario::Slots;
    use vellum_session::perturb;

    for slots in Slots::ALL {
        let mut tested = false;
        vellum_scenario::watch_with(&CARDS, scenario, slots, |s, _| {
            if !matches!(s.pending(), Pending::Casting(c) if matches!(c.step, CastStep::Target { .. })) {
                return;
            }
            let mut state = *s;
            let Step::Decide(d) = next(&mut state, table, &mut Scratch::new(), &mut Replay) else {
                panic!("the target choice must still be open");
            };
            let second = state.battlefield().iter().copied()
                .filter(|&slot| state.object(slot).face().is_face_down()).nth(1).unwrap();
            for (_, _, perturbation) in perturb::Perturbation::EACH {
                let choice = perturb::with(perturbation, || saved.find(table, &state, &d))
                    .expect("the saved answer has the same target");
                assert_eq!(d.candidates.option(choice), Some(Opt::Object(second)));
            }
            tested = true;
        }).unwrap_or_else(|e| panic!("{e}"));
        assert!(tested);
    }
}

fn assert_hidden_face_down_permanents(
    t: &vellum_engine::GameTable,
    obs: Observation<'_, vellum_engine::Small>,
) {
    let view = player_view(
        t,
        obs,
        Moment::Thinking {
            resolving: None,
            decision: None,
        },
        StopsSetting::SMART,
        &[],
    );
    let shown: Vec<_> = view
        .objects
        .iter()
        .filter(|o| o.facing == Facing::Down)
        .collect();
    assert_eq!(shown.len(), 2);
    for shown in shown {
        assert_eq!(shown.name, None);
        assert_eq!(shown.types, [CardType::Creature]);
        assert_eq!(
            shown.pt,
            Some(PowerToughness {
                power: 2,
                toughness: 2
            })
        );
    }
}

#[test]
fn a_face_down_cast_hides_which_revealed_hand_card_was_chosen() {
    use vellum_cards::names::{EXALTED_ANGEL, GATHAN_RAIDERS, PLAINS};
    use vellum_engine::card::FaceIx;
    use vellum_engine::{Choice, Opt, Replay, Scratch, Step, ZoneKey, apply, next};
    use vellum_scenario::{P0, P1, Scenario};

    let scenario = Scenario::new("Cast one of two previously seen cards face down")
        .hand(P0, &[EXALTED_ANGEL, GATHAN_RAIDERS])
        .battlefield(P0, &[PLAINS; 3]);
    let (table, mut state) = vellum_scenario::position(&CARDS, &scenario).unwrap();
    let hand = state.zone(ZoneKey::Of(P0, Zone::Hand));
    for name in [EXALTED_ANGEL, GATHAN_RAIDERS] {
        let slot = hand
            .filter(|slot| state.name(&table, slot) == name)
            .sole()
            .unwrap();
        state.board().set_known(P1, slot, true);
    }
    let mut scratch = Scratch::new();
    let Step::Decide(decision) = next(&mut state, &table, &mut scratch, &mut Replay) else {
        panic!("the caster must have priority");
    };
    let choice = (0..u16::try_from(decision.len()).unwrap())
        .map(Choice)
        .find(|&choice| {
            matches!(
                decision.candidates.option(choice),
                Some(Opt::Cast {
                    face: FaceIx::DOWN,
                    ..
                })
            )
        })
        .expect("a face-down cast");
    apply(&mut state, &table, &mut scratch, &mut Replay, choice);
    let spell = state
        .stack()
        .last()
        .and_then(vellum_engine::state::StackEntry::spell)
        .unwrap();
    assert!(Observation::new(&state, P0).knows(spell.slot));
    assert!(hand.all(|slot| !Observation::new(&state, P1).knows(slot)));
}

/// "Creatures you control have ward {1}.": a test-only enchantment over the real cards, so a
/// face-down creature gets ward from another permanent.
static WARD_ANTHEM: vellum_card::CardDef = vellum_card::CardDef {
    name: "Test Ward Anthem",
    shape: vellum_card::definition::Shape::Single,
    faces: &[vellum_card::Face {
        types: vellum_card::Types::ENCHANTMENT,
        abilities: &[vellum_card::Ability::static_ability(
            &vellum_card::LayerSpec {
                affected: vellum_card::Objects::All {
                    zone: Zone::Battlefield,
                    filter: vellum_card::Filter::All(&[
                        vellum_card::Filter::Types(vellum_card::Types::CREATURE),
                        vellum_card::Filter::Whose(&vellum_card::Players::You),
                    ]),
                },
                condition: None,
                modifications: &[vellum_card::Modification::grant(0)],
            },
        )],
        grants: &[vellum_card::Ability::ward(vellum_card::Cost::mana(
            vellum_card::ManaCost::generic(1),
        ))],
        has_mana_cost: true,
        ..vellum_card::Face::EMPTY
    }],
    tokens: &[],
};

/// Ward granted to a face-down creature triggers when an opponent targets it, and the
/// opponent's view of the trigger and of its source names no card (see CR 708.5): only the
/// face-down 2/2 and the ability its controller's other permanent grants.
#[test]
fn ward_on_a_face_down_creature_triggers_and_reveals_nothing_to_the_opponent() {
    use vellum_scenario::prelude::{P0, P1, Permanent, Resolve, Scenario, THEM, TurnStep, stack};
    use vellum_session::protocol::StackItem;
    static ADDED: &[&vellum_card::CardDef] = &[&WARD_ANTHEM];
    static TABLE: std::sync::LazyLock<vellum_engine::CardTable> =
        std::sync::LazyLock::new(|| vellum_engine::CardTable::overriding(&CARDS, ADDED));
    const ANGEL: &str = vellum_cards::names::EXALTED_ANGEL;
    const SCENARIO: Scenario = Scenario::new("An opponent targets a face-down creature with ward")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(ANGEL).face_down()])
        .battlefield(P0, &["Test Ward Anthem"])
        .battlefield(P1, &[vellum_cards::names::ISLAND; 3])
        .hand(P1, &[props::REMOVAL.card])
        .actions(&[
            THEM.casts(props::REMOVAL.card),
            THEM.targets(ANGEL),
            stack(2),
            Resolve,
        ]);
    let scenario = SCENARIO;
    let mut checked = false;
    vellum_scenario::visit(&TABLE, &scenario, |t, s, _| {
        if s.stack().len() < 2 {
            return;
        }
        let view = player_view(
            t,
            Observation::new(s, Seat::P1),
            Moment::Thinking {
                resolving: None,
                decision: None,
            },
            StopsSetting::SMART,
            &[],
        );
        let Some(StackItem::Ability {
            source,
            name,
            text,
            triggered,
            ..
        }) = view.stack.last()
        else {
            panic!("the ward trigger on top: {:?}", view.stack);
        };
        assert!(triggered);
        assert_ne!(name, ANGEL);
        assert!(!text.as_deref().unwrap_or("").contains(ANGEL), "{text:?}");
        let source = source.expect("the face-down creature");
        let o = view.objects.iter().find(|o| o.slot == source).unwrap();
        assert_eq!(o.facing, Facing::Down);
        assert_eq!(o.name, None);
        checked = true;
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(checked, "the ward trigger went on the stack");
}

/// A card hideaway exiled face down (CR 406.3): Shelldock Isle's controller looked at it and
/// still sees which card it is in exile, and the opponent sees only a face-down card with no
/// name, at every decision from the moment it is exiled until it is cast.
#[test]
fn a_card_hidden_by_hideaway_is_shown_only_to_its_controller() {
    use vellum_cards::library::keywords::hideaway::SCENARIOS;
    let mut moments = 0;
    vellum_scenario::visit(&CARDS, &SCENARIOS[0], |t, s, _| {
        let view = |viewer| {
            player_view(
                t,
                Observation::new(s, viewer),
                Moment::Thinking {
                    resolving: None,
                    decision: None,
                },
                StopsSetting::SMART,
                &[],
            )
            .objects
            .into_iter()
            .find(|o| o.zone == Zone::Exile.into())
        };
        let (Some(mine), Some(theirs)) = (view(Seat::P0), view(Seat::P1)) else {
            return;
        };
        moments += 1;
        assert_eq!(mine.slot, theirs.slot);
        assert_eq!(mine.name.as_deref(), Some(props::VANILLA.card));
        assert_eq!(theirs.name, None);
        assert_eq!(theirs.facing, Facing::Down);
        // The search's sampled games keep the card for its controller and deal the
        // opponent any card of the rest of the decklist there.
        let exiled = Observation::new(s, Seat::P1)
            .zone(ZoneKey::Of(Seat::P0, Zone::Exile))
            .sole()
            .expect("the hidden card is alone in exile");
        let mut rng = SplitMix64::new(7);
        let mut dealt = |viewer| {
            (0..20)
                .map(|_| {
                    Observation::new(s, viewer)
                        .determinize(t, &mut rng)
                        .definition_name(t, exiled)
                })
                .collect::<std::collections::HashSet<_>>()
                .len()
        };
        assert_eq!(dealt(Seat::P0), 1, "its controller's samples keep the card");
        assert!(dealt(Seat::P1) > 1, "the opponent's samples deal it anew");
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        moments > 0,
        "the scenario reached a decision with the card exiled"
    );
}

/// A disguised permanent (ward {2}, CR 702.21a) tells both players its ward, and a face-down
/// permanent without one (a megamorph card) tells neither player anything.
#[test]
fn a_disguised_permanent_shows_its_ward_to_both_players_and_a_morph_shows_none() {
    use vellum_scenario::prelude::{ME, P0, P1, Permanent, Scenario, TurnStep};
    const GATEKEEPER: &str = vellum_cards::names::UNYIELDING_GATEKEEPER;
    const DANCER: &str = vellum_cards::names::STRATUS_DANCER;
    const SCENARIO: Scenario = Scenario::new("Two face-down permanents")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(GATEKEEPER).face_down(),
                Permanent::new(DANCER).face_down(),
            ],
        )
        .actions(&[ME.passes()]);
    let mut checked = false;
    vellum_scenario::visit(&CARDS, &SCENARIO, |t, s, _| {
        for viewer in [Seat::P0, Seat::P1] {
            let view = player_view(
                t,
                Observation::new(s, viewer),
                Moment::Thinking {
                    resolving: None,
                    decision: None,
                },
                StopsSetting::SMART,
                &[],
            );
            let wards: Vec<_> = view
                .objects
                .iter()
                .filter(|o| o.facing == Facing::Down && o.zone == Zone::Battlefield.into())
                .map(|o| o.ward.as_deref())
                .collect();
            if wards.len() == 2 {
                checked = true;
                assert_eq!(wards.iter().filter(|w| **w == Some("Ward {2}")).count(), 1);
                assert_eq!(wards.iter().filter(|w| w.is_none()).count(), 1);
            }
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(checked);
}

/// "Exile all cards from your library face down" lets nobody look at them (see CR 406.3): neither
/// Inverter of Truth's controller nor an opponent is told which card any of them is.
#[test]
fn a_library_exiled_face_down_is_shown_to_nobody() {
    const INVERTED: Scenario = Scenario::new("Inverter of Truth hides the library it exiles")
        .battlefield(P0, &[names::SWAMP; 4])
        .hand(P0, &[names::INVERTER_OF_TRUTH, names::SWAMP])
        .library(P0, &[names::ISLAND, names::PLAINS, names::MOUNTAIN])
        .graveyard(P0, &[names::FOREST])
        .actions(&[
            ME.casts(names::INVERTER_OF_TRUTH),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Exile, 3),
            ME.plays(names::SWAMP),
        ]);
    let mut moments = 0;
    vellum_scenario::visit(&CARDS, &INVERTED, |t, s, _| {
        for viewer in [Seat::P0, Seat::P1] {
            let view = player_view(
                t,
                Observation::new(s, viewer),
                Moment::Thinking {
                    resolving: None,
                    decision: None,
                },
                StopsSetting::SMART,
                &[],
            );
            for card in (view.objects.iter()).filter(|o| o.zone == Zone::Exile.into()) {
                moments += 1;
                assert_eq!(card.name, None, "{viewer:?} is shown a card");
                assert_eq!(card.facing, Facing::Down);
            }
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        moments >= 6,
        "both players saw three cards exiled face down"
    );
}
