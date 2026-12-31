//! The rollout policy's answer to an effect that has a player sacrifice a number of
//! permanents of their choice (`Effect::SacrificeChosen`), as annihilator does: it keeps its
//! lands longest.

use crate::Other as _;
use vellum_engine::card::{
    Ability, Amount, CardDef, CardShape, CastTerms, ChoiceEffect, Cost, CostPart, Duration, Effect,
    Face, KeepEffect, ObjectAbility, Objects, Players, Prompt, Purpose, Types,
};
use vellum_engine::event::Sink;
use vellum_engine::filter::Filter;
use vellum_engine::state::CounterKind;
use vellum_engine::zone::Place;
use vellum_engine::{
    CardTable, Choice, DecisionKind, Decklist, Format, GameTable, Opt, Profile, Replay, Scratch,
    Seat, Slot, State, Step, Zone, ZoneKey, apply, next, observe,
};
use vellum_scenario::{Action, Live, P0, P1, Scenario};
use vellum_search::RolloutPolicy;

/// "{0}: Each opponent sacrifices three permanents of their choice."
static EDICT: CardDef = CardDef {
    name: "Test Edict",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_engine::card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::SacrificeChosen {
                player: Players::EachOpponent,
                filter: Filter::Any,
                count: Amount::Fixed(3),
                distinct_types: Types::NONE,
                other: false,
            }),
        ])],
};
static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_engine::card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
};
static WASTE: CardDef = CardDef {
    name: "Test Waste",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY.types(Types::LAND)],
};

static CARDS: CardTable = CardTable::new(&[&EDICT, &BEAR, &WASTE]);
const DECK: &Decklist = &[(1, "Test Edict"), (4, "Test Bear"), (35, "Test Waste")];

/// Of four lands and two creatures, a rollout seat told to sacrifice three gives up both
/// creatures and one land.
#[test]
fn a_rollout_sacrifices_its_lands_last() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let policy = RolloutPolicy::new(&t);
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    // Both players keep, up to the first priority.
    let me = loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended before it began");
        };
        if d.kind == DecisionKind::Priority {
            break d.player;
        }
        let keep = (0..d.len())
            .map(|i| Choice(i as u16))
            .find(|&c| d.candidates.option(c) == Some(Opt::Keep))
            .unwrap_or(Choice(0));
        apply(&mut s, &t, &mut x, &mut Replay, keep);
    };
    let them = me.other();
    let named = |s: &State, player: Seat, zone, name: &str| -> Vec<Slot> {
        let set = s.zone(ZoneKey::Of(player, zone));
        Slot::all()
            .filter(|&slot| set.contains(slot) && s.definition_name(&t, slot) == name)
            .collect()
    };
    let onto_battlefield = |s: &mut State, player, name, n| {
        let cards = [Zone::Hand, Zone::Library]
            .into_iter()
            .flat_map(|zone| named(s, player, zone, name))
            .take(n)
            .collect::<Vec<_>>();
        assert_eq!(cards.len(), n);
        for card in cards {
            s.move_object(&mut Sink::off(), card, Zone::Battlefield, Place::Top)
                .unwrap();
        }
    };
    onto_battlefield(&mut s, me, EDICT.name, 1);
    onto_battlefield(&mut s, them, WASTE.name, 4);
    onto_battlefield(&mut s, them, BEAR.name, 2);
    let edict = named(&s, me, Zone::Battlefield, EDICT.name)[0];

    let (mut activated, mut picks) = (false, 0);
    for _ in 0..50 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let choice = if d.prompt.purpose == Purpose::Sacrifice {
            assert_eq!(d.player, them);
            picks += 1;
            policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d)
        } else if picks > 0 {
            break;
        } else {
            let activate = Opt::Activate {
                slot: edict,
                ability: ObjectAbility::own(0),
            };
            let wanted = (0..d.len())
                .map(|i| Choice(i as u16))
                .find(|&c| !activated && d.candidates.option(c) == Some(activate));
            activated |= wanted.is_some();
            wanted.unwrap_or(Choice(0))
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    // The third, among interchangeable lands alone, has one answer and is made unasked.
    assert_eq!(picks, 2);
    assert!(named(&s, them, Zone::Battlefield, BEAR.name).is_empty());
    assert_eq!(named(&s, them, Zone::Battlefield, WASTE.name).len(), 3);
}

static EXILE_PLAYER: CardDef = CardDef {
    name: "Test Exile Player",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_engine::card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(3, 2)
        .abilities(&[
            Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&Effect::Sequence(
                &[
                    Effect::Choose {
                        player: Players::You,
                        among: Objects::All {
                            zone: Zone::Exile,
                            filter: Filter::All(&[
                                Filter::Owned(&Players::EachOpponent),
                                Filter::WithCounter(Some(CounterKind::Void)),
                            ]),
                        },
                        prompt: Prompt::new(Purpose::Choose),
                        optional: false,
                        hidden: false,
                    },
                    Effect::PermitCast {
                        player: Players::You,
                        cards: Objects::Those,
                        duration: Duration::EndOfTurn,
                        terms: CastTerms::PLAIN.played().free(),
                    },
                ],
            )),
        ])],
};

#[test]
fn a_rollout_keeps_the_creature_when_it_cannot_play_an_exiled_card() {
    static CARDS: CardTable = CardTable::new(&[&WASTE, &EXILE_PLAYER]);
    const SCENARIO: Scenario = Scenario::new("an exile play ability with no card to choose")
        .battlefield(P0, &["Test Exile Player"])
        .library(P0, &["Test Waste"; 8])
        .library(P1, &["Test Waste"; 8]);
    let mut live = Live::new(&CARDS, &SCENARIO).unwrap();
    let Step::Decide(decision) = live.position(Action::pass(P0)).unwrap() else {
        panic!("expected priority");
    };
    assert!((0..decision.len()).any(|i| {
        matches!(
            decision.candidates.option(Choice(i as u16)),
            Some(Opt::Activate { .. })
        )
    }));
    let t = live.table();
    let choice = RolloutPolicy::new(t).choose(
        t,
        vellum_engine::Observation::new(live.state(), P0),
        &decision,
    );
    assert_eq!(decision.candidates.option(choice), Some(Opt::Pass));
}

/// "{0}: Each opponent keeps a creature you choose, then sacrifices the rest."
static KEEP_ONE: CardDef = CardDef {
    name: "Test Keep One",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_engine::card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::Keep(KeepEffect::ByType {
                players: Players::EachOpponent,
                among: Filter::Any,
                types: &[Types::CREATURE],
                chosen_by_you: true,
            })),
        ])],
};
static GIANT: CardDef = CardDef {
    name: "Test Giant",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_engine::card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(6, 6)],
};

/// Activates the first ability [`P0`] may in `scenario`, lets a rollout choose what each player
/// keeps as it resolves, and returns the table, the state afterwards and the number of picks.
fn after_keeping(cards: &'static CardTable, scenario: &Scenario) -> (GameTable, State, u32) {
    let mut live = Live::new(cards, scenario).unwrap();
    let Step::Decide(priority) = live.position(Action::pass(P0)).unwrap() else {
        panic!("expected priority");
    };
    let activate = (0..priority.len())
        .map(Choice::at)
        .find(|&c| matches!(priority.candidates.option(c), Some(Opt::Activate { .. })))
        .unwrap();
    let t = live.table().clone();
    let policy = RolloutPolicy::new(&t);
    let mut s = *live.state();
    let mut x = Scratch::new();
    apply(&mut s, &t, &mut x, &mut Replay, activate);
    let mut picks = 0;
    for _ in 0..20 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let choice = if d.prompt.purpose == Purpose::KeepByType {
            assert_eq!(d.player, P0);
            picks += 1;
            policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d)
        } else if picks > 0 {
            break;
        } else {
            Choice(0)
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    (t, s, picks)
}

/// A rollout seat that chooses what its opponent keeps leaves them the smaller creature.
#[test]
fn a_rollout_leaves_an_opponent_their_least_creature() {
    static CARDS: CardTable = CardTable::new(&[&KEEP_ONE, &BEAR, &GIANT]);
    const SCENARIO: Scenario = Scenario::new("choosing what an opponent keeps")
        .battlefield(P0, &["Test Keep One"])
        .battlefield(P1, &["Test Giant", "Test Bear"])
        .library(P0, &["Test Bear"; 8])
        .library(P1, &["Test Bear"; 8]);
    let (t, s, picks) = after_keeping(&CARDS, &SCENARIO);
    let left = |name: &str| {
        let set = s.zone(ZoneKey::Of(P1, Zone::Battlefield));
        Slot::all()
            .filter(|&slot| set.contains(slot) && s.definition_name(&t, slot) == name)
            .count()
    };
    assert_eq!((picks, left("Test Bear"), left("Test Giant")), (1, 1, 0));
}

/// Nettlevine Blight's next host is sacrificed in its turn, so a rollout seat moves it onto a land
/// and not onto its greatest creature.
#[test]
fn a_rollout_moves_nettlevine_blight_onto_its_least_permanent() {
    use vellum_cards::names::{COLOSSAL_DREADMAW, GRIZZLY_BEARS, NETTLEVINE_BLIGHT, SWAMP};
    const SCENARIO: Scenario = Scenario::new("choosing what Nettlevine Blight enchants next")
        .battlefield(
            P0,
            &[
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                GRIZZLY_BEARS,
                COLOSSAL_DREADMAW,
            ],
        )
        .hand(P0, &[NETTLEVINE_BLIGHT])
        .library(P0, &[SWAMP; 8])
        .library(P1, &[SWAMP; 8]);
    let mut live = Live::new(&vellum_cards::CARDS, &SCENARIO).unwrap();
    live.position(Action::pass(P0)).unwrap();
    let t = live.table();
    let policy = RolloutPolicy::new(t);
    let mut s = *live.state();
    let mut x = Scratch::new();
    for _ in 0..200 {
        let Step::Decide(d) = next(&mut s, t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let choices = || (0..d.len()).map(Choice::at);
        let option = |wanted: &dyn Fn(Opt) -> bool| {
            choices().find(|&c| d.candidates.option(c).is_some_and(wanted))
        };
        let moves = d.prompt.purpose == Purpose::AttachTo;
        let choice = if moves {
            assert_eq!(d.player, P0);
            policy.choose(t, observe(&s, t, &mut x, d.decider), &d)
        } else {
            option(&|o| matches!(o, Opt::Cast { .. }))
                .or_else(|| option(&|o| o == Opt::Pass))
                .or_else(|| {
                    let bear = |&slot: &Slot| s.definition_name(t, slot) == GRIZZLY_BEARS;
                    let place = d.object_candidates().position(|slot| bear(&slot));
                    place.map(Choice::at)
                })
                .unwrap_or(Choice(0))
        };
        apply(&mut s, t, &mut x, &mut Replay, choice);
        if moves {
            next(&mut s, t, &mut x, &mut Replay);
            let blight = Slot::all()
                .find(|&slot| {
                    s.battlefield().contains(&slot)
                        && s.definition_name(t, slot) == NETTLEVINE_BLIGHT
                })
                .expect("the Aura moved");
            let host = s.object(blight).attached_to().unwrap();
            assert_eq!(s.definition_name(t, host), SWAMP);
            return;
        }
    }
    panic!("nobody was asked what the Aura enchants next");
}

/// Every creature chosen for Negan, the Cold-Blooded is sacrificed, so the player who loses them
/// chooses their least valuable, and Negan's controller the most.
#[test]
fn a_rollout_chooses_in_secret_for_the_player_it_is() {
    use vellum_cards::names::{
        COLOSSAL_DREADMAW, GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN, NEGAN_THE_COLD_BLOODED, PLAINS,
        SWAMP,
    };
    const SCENARIO: Scenario = Scenario::new("choosing creatures for Negan, the Cold-Blooded")
        .battlefield(P0, &[MOUNTAIN, PLAINS, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[NEGAN_THE_COLD_BLOODED])
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, COLOSSAL_DREADMAW])
        .library(P0, &[SWAMP; 8])
        .library(P1, &[SWAMP; 8]);
    let mut live = Live::new(&vellum_cards::CARDS, &SCENARIO).unwrap();
    live.position(Action::pass(P0)).unwrap();
    let t = live.table();
    let policy = RolloutPolicy::new(t);
    let mut s = *live.state();
    let mut x = Scratch::new();
    let mut picked = Vec::new();
    for _ in 0..40 {
        let Step::Decide(d) = next(&mut s, t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let choice = if d.prompt.purpose == Purpose::Choose {
            let choice = policy.choose(t, observe(&s, t, &mut x, d.decider), &d);
            let slot = d.candidates.object(choice).expect("a creature");
            picked.push((d.player, s.definition_name(t, slot)));
            choice
        } else {
            let option = |wanted: &dyn Fn(Opt) -> bool| {
                (0..d.len())
                    .map(Choice::at)
                    .find(|&c| d.candidates.option(c).is_some_and(wanted))
            };
            option(&|o| matches!(o, Opt::Cast { .. }))
                .or_else(|| option(&|o| o == Opt::Pass))
                .unwrap_or(Choice(0))
        };
        apply(&mut s, t, &mut x, &mut Replay, choice);
        if picked.len() == 2 {
            break;
        }
    }
    assert_eq!(picked, [(P0, COLOSSAL_DREADMAW), (P1, GRIZZLY_BEARS)]);
}

/// "{0}: For each player, you choose an artifact that player controls. Then each player
/// sacrifices all other nonland permanents they control."
static ARROGANCE: CardDef = CardDef {
    name: "Test Arrogance",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_engine::card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Choice(
            ChoiceEffect::ChooseByTypeSacrificeRest {
                players: Players::EachPlayer,
                choose_from: Filter::Any,
                among: Filter::Not(&Filter::Types(Types::LAND)),
                types: &[Types::ARTIFACT],
            },
        ))])],
};
static CITADEL: CardDef = CardDef {
    name: "Test Citadel",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY.types(Types::ARTIFACT.union(Types::LAND))],
};
static TRINKET: CardDef = CardDef {
    name: "Test Trinket",
    shape: CardShape::Single,
    tokens: &[],
    faces: &[Face::EMPTY
        .cost(vellum_engine::card::ManaCost::NONE)
        .types(Types::ARTIFACT)],
};

/// Where an unchosen land stays anyway, a rollout seat keeps its nonland artifact over its
/// artifact land, and has its opponent keep their artifact land and so lose the other artifact.
#[test]
fn a_rollout_never_spends_a_keep_on_its_own_spared_land() {
    static CARDS: CardTable = CardTable::new(&[&ARROGANCE, &CITADEL, &TRINKET, &BEAR]);
    const SCENARIO: Scenario = Scenario::new("keeping beside an artifact land")
        .battlefield(P0, &["Test Arrogance", "Test Citadel", "Test Trinket"])
        .battlefield(P1, &["Test Citadel", "Test Trinket"])
        .library(P0, &["Test Bear"; 8])
        .library(P1, &["Test Bear"; 8]);
    let (t, s, picks) = after_keeping(&CARDS, &SCENARIO);
    assert_eq!(picks, 2);
    let left = |seat: Seat, name: &str| {
        let set = s.zone(ZoneKey::Of(seat, Zone::Battlefield));
        Slot::all()
            .filter(|&slot| set.contains(slot) && s.definition_name(&t, slot) == name)
            .count()
    };
    assert_eq!((left(P0, "Test Citadel"), left(P0, "Test Trinket")), (1, 1));
    assert_eq!((left(P1, "Test Citadel"), left(P1, "Test Trinket")), (1, 0));
}
