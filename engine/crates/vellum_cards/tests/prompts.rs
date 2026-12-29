//! What every decision says of its prompt ([`vellum_engine::card::Prompt`]), as the cards'
//! scenarios reach it: a consumer folds a run of picks into one prompt from the record alone,
//! so the record must keep to the rules its shape and part set.

use vellum_cards::props::Prop;
use vellum_cards::{CARDS, names};
use vellum_engine::card::{Colors, Part, Place, Purpose, Rewrite, Shape};
use vellum_engine::event::Event;
use vellum_engine::ids::SlotId;
use vellum_engine::layout::Queue;
use vellum_engine::state::{CastStep, Pending};
use vellum_engine::{
    Bitboard, Candidates, CardTable, Decision, DecisionKind, GameTable, Layout, Opt, Scratch, Seat,
    State, Zone, ZoneKey, paused_events, view,
};
#[path = "fixtures/optional_payment.rs"]
mod optional_payment;

use vellum_scenario::prelude::{ME, P0, P1, Resolve, THEM, TurnStep, advance_to, stack};
use vellum_scenario::{Action, Assertion, DecisionVisitor, Pick, Scenario, visit_with_layout};

#[test]
fn protection_from_a_color_added_on_the_stack_prevents_casting() {
    const fn unsummon_available(available: bool) -> Action {
        Action::Assert {
            assertion: Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: names::UNSUMMON,
                available,
            },
        }
    }
    const SCENARIO: Scenario =
        Scenario::new("Painter's Servant makes Unsummon red under Absolute Law")
            .battlefield(
                P0,
                &[
                    names::ABSOLUTE_LAW,
                    names::PLAINS,
                    names::PLAINS,
                    names::ISLAND,
                ],
            )
            .battlefield(P1, &[names::ROVING_HARPER])
            .hand(
                P0,
                &[names::PAINTERS_SERVANT, names::UNSUMMON, names::PLAINS],
            )
            .actions(&[
                unsummon_available(true),
                ME.casts(names::PAINTERS_SERVANT),
                Resolve,
                ME.chooses_color(Colors::RED),
                unsummon_available(false),
            ]);
    vellum_scenario::run(&CARDS, &SCENARIO).unwrap();
}

#[test]
fn generated_serene_heart_destroys_both_players_auras() {
    let card = CARDS.get(names::SERENE_HEART).unwrap();
    let generated = vellum_cards::derive::for_card(card);
    assert!(generated.failures.is_empty(), "{:?}", generated.failures);
    assert!(generated.scenarios.iter().any(|scenario| {
        let Some(cast) = scenario.actions.iter().position(|action| {
            matches!(
                action,
                Action::Cast {
                    card: names::SERENE_HEART,
                    ..
                }
            )
        }) else {
            return false;
        };
        let before = scenario.actions(&scenario.actions[..cast]);
        let board = vellum_scenario::outcome(&CARDS, &before).unwrap();
        let after = vellum_scenario::outcome(&CARDS, scenario).unwrap();
        [(P0, names::HOLY_STRENGTH), (P1, names::BUOYANCY)]
            .into_iter()
            .all(|(seat, aura)| {
                board.iter().any(|fact| {
                    matches!(fact, Assertion::Controls { player, card, count: 1 }
                        if *player == seat && *card == aura)
                }) && after.iter().any(|fact| {
                    matches!(fact, Assertion::Count {
                        player, zone: Zone::Graveyard, card: Some(card), count: 1
                    } if *player == seat && *card == aura)
                })
            })
    }));
}

#[test]
fn generated_evoke_scenarios_answer_the_enters_trigger_in_both_orders() {
    let card = CARDS.get(names::SUBTLETY).expect("Subtlety is implemented");
    let generated = vellum_cards::derive::for_card(card);
    assert!(generated.failures.is_empty(), "{:?}", generated.failures);

    for ability in [0, 1] {
        assert!(
            generated.scenarios.iter().any(|scenario| {
                let ordered = scenario.actions.iter().position(|action| {
                    matches!(
                        action,
                        Action::Answer {
                            pick: Pick::Trigger { card: names::SUBTLETY, ability: chosen },
                            ..
                        } if *chosen == ability
                    )
                });
                let Some(ordered) = ordered else {
                    return false;
                };
                if !scenario.actions[ordered + 1..].iter().any(|action| {
                    matches!(
                        action,
                        Action::Answer {
                            kind: DecisionKind::YesNo,
                            ..
                        }
                    )
                }) {
                    return false;
                }
                let mut actions = scenario.actions.to_vec();
                actions.push(ME.has(Zone::Graveyard, names::SUBTLETY, 1));
                actions.push(ME.has(Zone::Exile, Prop::UntargetedSpell, 1));
                actions.push(ME.library_top(&[Prop::Vanilla]));
                vellum_scenario::run(&CARDS, &scenario.actions(Vec::leak(actions))).is_ok()
            }),
            "no evoked Subtlety scenario with ability {ability} stacked first"
        );
    }
}

/// Every decision the scenarios reach, with the state it is asked in. For a question a
/// resolving spell or ability asks, the state includes the effects resolved so far.
fn decisions(scenarios: &[Scenario], mut each: impl FnMut(&str, &State, &Decision)) {
    for scenario in scenarios {
        vellum_scenario::visit(&CARDS, scenario, |t, s, d| {
            each(scenario.name, view(s, t, &mut Scratch::new()), d);
        })
        .unwrap_or_else(|e| panic!("{e}"));
    }
}

/// The objects a decision's candidates name, for picks among objects.
fn offered<L: Layout>(d: &Decision<L>) -> Bitboard<L::Slot> {
    match &d.candidates {
        Candidates::Objects(cards) => *cards,
        Candidates::Options(_) | Candidates::Catalog(_) | Candidates::NumberRange(_) => d
            .candidates
            .options()
            .filter_map(|o| match o {
                Opt::Object(slot) => Some(slot),
                _ => None,
            })
            .collect(),
    }
}

#[test]
fn every_decision_says_a_prompt_its_shape_and_part_allow() {
    for &(card, scenarios) in vellum_cards::scenarios() {
        for scenario in scenarios {
            let mut check = CheckPrompt {
                card,
                scenario: scenario.name,
                ..CheckPrompt::default()
            };
            visit_with_layout(&CARDS, scenario, &mut check).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

#[derive(Default)]
struct CheckPrompt<'a> {
    card: &'a str,
    scenario: &'a str,
    prev_yes_no_purpose: Option<Purpose>,
    prev_yes_no_mana: bool,
    previous_hand: Option<(Seat, u32)>,
    // The card a yes/no asked about and how many events preceded the question.
    previous_card: Option<(usize, usize)>,
    prev_resolving: bool,
    previous_step: Option<(u16, TurnStep)>,
}

impl CheckPrompt<'_> {
    fn check_sequence<L: Layout>(
        &mut self,
        table: &GameTable,
        state: &State<L>,
        d: &Decision<L>,
        at: &str,
    ) {
        let Self {
            prev_yes_no_purpose,
            prev_yes_no_mana,
            previous_hand,
            previous_card,
            prev_resolving,
            previous_step,
            ..
        } = self;
        let mut scratch = Scratch::recording();
        let visible = view(state, table, &mut scratch);
        let hand_count = visible.zone(ZoneKey::Of(d.player, Zone::Hand)).count();
        // A card drawn after a yes/no can itself be chosen: discarded, or one of Sylvan
        // Library's "two cards in your hand drawn this turn". The choice must wait until that
        // card is in the hand, so the questions cannot be folded into one.
        let drew_before_choice =
            previous_hand.is_some_and(|(player, count)| player == d.player && hand_count > count);
        // UI Conventions, exception 3 ("No question before a choice"): a standalone yes/no
        // ("may") must not be followed directly by a choice that the same ability makes
        // (a search is excluded here because declining to search skips the shuffle, and so is the
        // choice of which zones it looks in, which comes first).
        // A trigger announces its targets after the resolving ability asked for payment. When
        // an opponent chooses a target, the trigger can first ask which opponent will choose.
        // A spell cast during resolution (madness) also asks for its own targets, and for X if
        // its madness cost has X (declining puts it into the graveyard without casting it, so the
        // yes/no cannot fold into choosing X). A copy can keep the original's target or take a
        // new one once the player has agreed to make it.
        let asks_for_targets = match state.pending() {
            Pending::Casting(c) => {
                *prev_resolving
                    && c.triggered()
                    && (d.prompt.purpose == Purpose::Target || c.step == CastStep::TargetChooser)
            }
            Pending::Resolving(_) => {
                matches!(d.prompt.purpose, Purpose::Target | Purpose::Retarget)
                    || (*prev_yes_no_purpose == Some(Purpose::Madness)
                        && d.prompt.purpose == Purpose::X)
            }
            _ => false,
        };
        // The question and the choice must be put to the same player: provoke's "may" is
        // answered by its controller, and the provoked creature's controller then declares
        // blockers, which is a different decision of a different step.
        // Agreeing to pay mana in a resolving ability (for example, Phantasmal Forces' upkeep
        // paid through Phyrexian Altar, or Arni Metalbrow's "you may pay {1}{R}. If you do, you
        // may put a creature card from your hand...") cannot be folded into the mana payment or
        // the choice gated behind paying mana.
        let pays_offered_mana =
            *prev_yes_no_mana && matches!(state.pending(), Pending::Resolving(_));
        // A player can decline to reveal a card. Once they show it to everyone, the next
        // choice (such as which mana its colors supply) cannot undo that reveal. A paused
        // resolution replays from the start, so count only events after the question.
        let revealed_before_choice = previous_card.is_some_and(|(card, before)| {
            paused_events(state, table, &mut scratch)
                .iter()
                .skip(before)
                .any(|tagged| {
                    matches!(tagged.event, Event::Reveal { player, slot, .. }
                        if player == d.player && slot.index() == card)
                })
        });
        // Cipher's encode pick is already optional (`ChooseUpTo` with `Done` to decline); a
        // preceding yes/no belongs to an earlier instruction of the same spell (for example,
        // Hidden Strings' "you may tap or untap another target permanent").
        let searches = d.prompt.purpose.is_search() || d.prompt.purpose == Purpose::SearchZone;
        // An optional dig ("you may look at the top X cards of your library. If you do, put one
        // on top and the rest on the bottom in any order") cannot fold its yes/no into the
        // `Arrange` chooser: opening the chooser would show private library cards before the
        // player agreed to look, and declining leaves the library untouched.
        let arranges_after_may = *prev_yes_no_purpose == Some(Purpose::May)
            && matches!(state.pending(), Pending::Resolving(_))
            && d.prompt.purpose == Purpose::Arrange;
        // A replacement can ask whether to move each card to a library. The owner can only
        // order the cards after those answers establish which cards are going there.
        let orders_replaced_moves =
            *prev_yes_no_purpose == Some(Purpose::Move) && d.prompt.purpose == Purpose::PileOrder;
        let same_player = previous_hand.is_none_or(|(player, _)| player == d.player);
        let step = (state.turn().number(), state.turn().step());
        let same_step = previous_step.is_none_or(|prev| prev == step);
        if prev_yes_no_purpose.is_some()
            && same_player
            && same_step
            && !asks_for_targets
            && !pays_offered_mana
            && d.prompt.purpose != Purpose::Mulligan
            && d.prompt.purpose != Purpose::EncodeCreature
            && !searches
            && !arranges_after_may
            && !orders_replaced_moves
            && !drew_before_choice
            && !revealed_before_choice
            && !matches!(d.kind, DecisionKind::Priority | DecisionKind::YesNo)
        {
            panic!("yes/no question followed directly by a choice: {at}");
        }
        let is_yes_no = d.kind == DecisionKind::YesNo && d.prompt.shape() == Shape::YesNo;
        *prev_yes_no_purpose = is_yes_no.then_some(d.prompt.purpose);
        *prev_yes_no_mana = is_yes_no && !d.prompt.cost.is_zero();
        *previous_hand = is_yes_no.then_some((d.player, hand_count));
        *previous_step = is_yes_no.then_some(step);
        *prev_resolving = matches!(state.pending(), Pending::Resolving(_));
        *previous_card = if is_yes_no && *prev_resolving {
            d.about.sole().map(|slot| {
                (
                    slot.index(),
                    paused_events(state, table, &mut scratch).len(),
                )
            })
        } else {
            None
        };
    }
}

impl DecisionVisitor for CheckPrompt<'_> {
    fn decision<L: Layout>(&mut self, table: &GameTable, state: &State<L>, d: &Decision<L>) {
        let at = format!("{} / {}: {d:?}", self.card, self.scenario);
        self.check_sequence(table, state, d, &at);
        let (shape, part) = (d.prompt.shape(), d.prompt.part);
        // Each part belongs to the shapes whose runs have it.
        let fits = match part {
            Part::Pick => !matches!(shape, Shape::Split),
            Part::Whether | Part::Instead | Part::Count => shape == Shape::Pick,
            // ExiledPiles is a two-step Mode choice: First chooses which pile turns face up,
            // and Second chooses which pile to put into hand.
            Part::First | Part::Second => {
                shape == Shape::Split || d.prompt.purpose == Purpose::ExiledPiles
            }
            Part::Aim => matches!(shape, Shape::Declare | Shape::Throw),
            Part::Plan => shape == Shape::Pay,
            Part::CostedMode => shape == Shape::Mode,
        };
        assert!(fits, "{part:?} is no part of {shape:?}: {at}");
        // A yes or no is a prompt of that shape, or opens a pick's run.
        if d.kind == DecisionKind::YesNo {
            assert!(
                shape == Shape::YesNo || matches!(part, Part::Whether | Part::Instead),
                "{at}"
            );
        }
        // `Instead` offers one object in place of several and has no Decline, so a player who
        // may refuse outright is asked `Whether`.
        if part == Part::Instead {
            assert!(d.prompt.most > 1, "one card in place of one: {at}");
        }
        check_candidates(table, state, d, &at);
        // A split names where its first cards go, except separating cards into two piles
        // whose destinations the next choice decides.
        if shape == Shape::Split && !d.prompt.purpose.separates() {
            assert_ne!(d.prompt.places[0], Place::None, "{at}");
        }
    }
}

fn check_candidates<L: Layout>(table: &GameTable, state: &State<L>, d: &Decision<L>, at: &str) {
    // The object set is what the shape and part say it is, and nothing elsewhere.
    match (d.prompt.shape(), d.prompt.part) {
        (_, Part::Whether | Part::Instead | Part::Aim) => {
            assert!(!d.about.is_empty(), "nothing to pick among or aim: {at}");
        }
        (Shape::YesNo | Shape::Mode, _) => {}
        // An optional sacrifice payment can name the permanent that owes the cost in
        // `about`. The chooser may sacrifice any of their permanents the cost accepts,
        // including the named permanent when the cost does not require another one.
        (Shape::Pick, Part::Pick) if d.prompt.purpose == Purpose::MaySacrifice => {
            assert_controlled_battlefield_candidates(state, d.player, offered(d), at);
            assert_eq!(
                d.candidates.options().any(|option| option == Opt::Done),
                d.prompt.most == d.prompt.count,
                "declining is only offered before the first pick: {at}"
            );
        }
        (Shape::Pick, Part::Pick)
            if matches!(d.prompt.purpose, Purpose::EnterAsCopy | Purpose::Enchant) =>
        {
            // The entering object supplies the prompt's name. Only other objects can be
            // copied or enchanted.
            assert_eq!(d.about.count(), 1, "missing entering object: {at}");
            assert!(
                (offered(d) & d.about).is_empty(),
                "source is a candidate: {at}"
            );
        }
        // Devour, returning a permanent as something enters, and enlist: the entering
        // permanent or attacking creature is what the question is about, and it is not among
        // the permanents offered. Each offered permanent is on the battlefield under the
        // chooser's control.
        (Shape::Pick, _)
            if matches!(
                d.prompt.purpose,
                Purpose::Sacrifice | Purpose::ReturnToHandCost
            ) && d.about.count() == 1 =>
        {
            assert_battlefield_candidates_exclude_subject(state, d, "entering object", at);
        }
        (Shape::Pick, Part::Pick) if d.prompt.purpose == Purpose::Enlist => {
            assert_eq!(d.about.count(), 1, "missing attacking creature: {at}");
            assert_battlefield_candidates_exclude_subject(state, d, "attacker", at);
        }
        // An attachment entering attached names itself in `about` and offers the chooser's
        // permanents that can host it.
        (Shape::Pick, Part::Pick)
            if d.prompt.purpose == Purpose::Choose
                && d.about.sole().is_some_and(|slot| {
                    state.object(slot).zone() != Zone::Battlefield
                        && state
                            .definition(slot)
                            .face(table)
                            .abilities
                            .iter()
                            .any(|ability| {
                                ability.replacement().is_some_and(|replacement| {
                                    matches!(
                                        replacement.rewrite,
                                        Rewrite::EntersAttachedToChosen(_)
                                    )
                                })
                            })
                }) =>
        {
            assert_battlefield_candidates_exclude_subject(state, d, "entering attachment", at);
        }
        // Exiling cards from a graveyard as something enters: the question is about the
        // entering object, and each offered card is in the chooser's graveyard.
        (Shape::Pick, Part::Pick)
            if d.prompt.purpose == Purpose::ExileCost
                && d.about.count() == 1
                && (offered(d) & d.about).is_empty() =>
        {
            let graveyard = state.zone(ZoneKey::Of(d.player, Zone::Graveyard));
            assert!(
                (offered(d) & !graveyard).is_empty(),
                "candidate is not in the chooser's graveyard: {at}"
            );
        }
        // Cipher: `about` is the spell card being encoded, and each offered permanent is a
        // creature on the battlefield under the chooser's control.
        (Shape::Pick, Part::Pick) if d.prompt.purpose == Purpose::EncodeCreature => {
            assert_eq!(d.about.count(), 1, "missing encoded card: {at}");
            assert_battlefield_candidates_exclude_subject(state, d, "encoded card", at);
        }
        // An Equipment attaching to one of several newly created creatures: `about` is the
        // Equipment being attached, and the Equipment itself is not among the offered hosts.
        // Because the engine rewinds to the start of the resolution while asking, the newly
        // created tokens are not on `state.battlefield()` yet. Sidequest: Play Blitzball asks
        // `Purpose::Attach` with no `about` set.
        (Shape::Pick, Part::Pick) if d.prompt.purpose == Purpose::Attach && !d.about.is_empty() => {
            assert_eq!(d.about.count(), 1, "missing equipment to attach: {at}");
            assert!(
                (offered(d) & d.about).is_empty(),
                "equipment is a candidate: {at}"
            );
        }
        // Removing counters from permanents as something enters (Sin, Unending Cataclysm):
        // `about` is the entering object, and each offered permanent is on the battlefield
        // (under any player's control) and is not the entering object.
        (Shape::Pick, Part::Pick)
            if d.prompt.purpose == Purpose::RemoveCounterEach && !d.about.is_empty() =>
        {
            assert_eq!(d.about.count(), 1, "missing entering object: {at}");
            let offered = offered(d);
            assert!(
                (offered & d.about).is_empty(),
                "entering object is a candidate: {at}"
            );
            let on_battlefield: Bitboard<L::Slot> = state.battlefield().iter().copied().collect();
            assert!(
                (offered & !on_battlefield).is_empty(),
                "candidate is not a permanent: {at}"
            );
        }
        // Several replacements of one draw that come from one permanent, as two activations of
        // Words of War do: `about` is that permanent, and each is offered as what it targets. One
        // whose target has left is offered as the permanent, so that may be a candidate too.
        (Shape::Pick, Part::Pick)
            if d.prompt.purpose == Purpose::Replace && !d.about.is_empty() =>
        {
            assert!(d.len() > 1, "one replacement is no choice: {at}");
            let is_target = |option| match option {
                Opt::Player(_) => true,
                Opt::Object(slot) => !d.about.contains(slot),
                _ => false,
            };
            assert!(
                d.candidates.options().any(is_target),
                "no replacement is offered as its target: {at}"
            );
        }
        // Separating permanents into piles: `about` names the permanents already placed in a
        // pile, which are excluded from the remaining candidates offered for the next pile.
        (Shape::Split, Part::First) if d.prompt.purpose == Purpose::SeparateRevealed => {
            assert!(
                (offered(d) & d.about).is_empty(),
                "permanent already in a pile is a candidate: {at}"
            );
        }
        // The pick after a `Whether` keeps the set its candidates stand for.
        _ => assert!(
            (offered(d) & !d.about).is_empty() || d.about.is_empty(),
            "{at}"
        ),
    }
}

fn assert_battlefield_candidates_exclude_subject<L: Layout>(
    state: &State<L>,
    d: &Decision<L>,
    subject: &str,
    at: &str,
) {
    let offered = offered(d);
    assert!(
        (offered & d.about).is_empty(),
        "{subject} is a candidate: {at}"
    );
    assert_controlled_battlefield_candidates(state, d.player, offered, at);
}

fn assert_controlled_battlefield_candidates<L: Layout>(
    state: &State<L>,
    chooser: Seat,
    offered: Bitboard<L::Slot>,
    at: &str,
) {
    let on_battlefield: Bitboard<L::Slot> = state.battlefield().iter().copied().collect();
    assert!(
        (offered & !on_battlefield).is_empty(),
        "candidate is not a permanent: {at}"
    );
    assert!(
        offered.all(|p| state.controller(p) == chooser),
        "candidate is not the chooser's: {at}"
    );
}

#[test]
fn payment_precedes_the_target_of_a_new_reflexive_ability() {
    use optional_payment::{PAYER, PAYER_NAME};
    use vellum_card::CounterKind;
    use vellum_scenario::Counters;

    const SCENARIO: Scenario =
        Scenario::new("Pay energy, then choose the reflexive ability's target")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[PAYER_NAME])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 3,
                }],
            )
            .actions(&[
                ME.attacks_with(PAYER_NAME),
                Resolve,
                ME.yes(),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.player_counters(CounterKind::Energy, 0),
                THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
            ]);
    check_fixture(&PAYER, &SCENARIO);
}

#[test]
#[should_panic(expected = "yes/no question followed directly by a choice")]
fn a_foldable_choice_in_the_same_resolution_is_rejected() {
    use vellum_card::prelude::*;
    const CHOOSER_NAME: &str = "Test Optional Choice";
    static CHOOSER: CardDef = Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .named(CHOOSER_NAME)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&may(
            you(),
            &sequence(&[
                choose(
                    you(),
                    permanents(Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                Effect::Tap(those()),
            ]),
        ))])
        .card();

    const SCENARIO: Scenario =
        Scenario::new("A standalone may asks who to tap in the same resolution")
            .battlefield(P0, &[CHOOSER_NAME, Prop::Vanilla, Prop::Flier])
            .actions(&[
                Action::activate(P0, CHOOSER_NAME, 0),
                Resolve,
                ME.yes(),
                ME.picks(Prop::Vanilla),
            ]);
    check_fixture(&CHOOSER, &SCENARIO);
}

fn check_fixture(def: &'static vellum_card::CardDef, scenario: &Scenario) {
    let cards = Box::leak(Box::new(CardTable::overriding(
        &CARDS,
        Vec::leak(vec![def]),
    )));
    let mut check = CheckPrompt {
        card: def.name,
        scenario: scenario.name,
        ..CheckPrompt::default()
    };
    visit_with_layout(cards, scenario, &mut check).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_discard_run_counts_down_and_its_alternative_names_the_basic_lands() {
    let mut instead = false;
    let mut left = Vec::new();
    decisions(&[THIRST], |_, s, d| {
        if d.prompt.purpose != Purpose::Discard {
            return;
        }
        if d.prompt.part == Part::Instead {
            // Two cards, unless one of these: every one a card in the player's hand.
            assert_eq!(d.prompt.most, 2);
            assert!((d.about & !s.zone(ZoneKey::Of(d.player, Zone::Hand))).is_empty());
            instead = true;
        } else {
            left.push(d.prompt.most);
        }
    });
    assert!(instead, "no scenario offers the basic land");
    assert!(left.contains(&2), "no scenario discards two: {left:?}");
    assert!(left.iter().all(|&most| (1..=2).contains(&most)), "{left:?}");
}

#[test]
fn a_look_keeps_its_cards_from_the_yes_or_no_through_the_pick() {
    let mut picked = false;
    for scenario in [TRAINER, SPELLBINDER] {
        let mut whether = None;
        decisions(&[scenario], |_, s, d| {
            if d.prompt.purpose != Purpose::Look {
                return;
            }
            // The cards lie together in one player's library or hand: where any one of them
            // is, the rest are.
            let mut about = vellum_engine::Slot::all().filter(|&slot| (d.about).contains(slot));
            let first = s.object(about.next().expect("cards to look at"));
            assert!(matches!(first.zone(), Zone::Library | Zone::Hand));
            assert!(
                (d.about
                    & !s.zone(ZoneKey::Of(
                        first
                            .owner()
                            .expect("a card in a hand or library of its own"),
                        first.zone()
                    )))
                .is_empty()
            );
            if d.prompt.part == Part::Whether {
                whether = Some(d.about);
            } else {
                assert_eq!(Some(d.about), whether, "the pick's set is the question's");
                assert!((offered(d) & !d.about).is_empty());
                picked = true;
            }
        });
    }
    assert!(picked, "no look reached its pick");
}

const THIRST: Scenario =
    Scenario::new("Thirst for Discovery: discarding two cards with a basic land in hand")
        .battlefield(P0, &[names::ISLAND; 3])
        .hand(P0, &[names::THIRST_FOR_DISCOVERY])
        .library(
            P0,
            &[
                names::PLAINS,
                Prop::Artifact,
                names::COUNTERSPELL,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.casts(names::THIRST_FOR_DISCOVERY),
            Resolve,
            ME.no(),
            ME.picks(Prop::Artifact),
            ME.picks(names::PLAINS),
            ME.has(Zone::Graveyard, Prop::Artifact, 1),
            ME.has(Zone::Graveyard, names::PLAINS, 1),
            ME.has(Zone::Hand, names::COUNTERSPELL, 1),
        ]);

const TRAINER: Scenario = Scenario::new("Thundertrap Trainer takes a spell")
    .hand(P0, &[names::THUNDERTRAP_TRAINER])
    .battlefield(P0, &[names::ISLAND; 2])
    .library(
        P0,
        &[
            names::PLAINS,
            Prop::Instant,
            Prop::Flier,
            names::OUST,
            Prop::Artifact,
        ],
    )
    .library(P1, &[names::PLAINS])
    .actions(&[
        ME.casts(names::THUNDERTRAP_TRAINER),
        Resolve,
        Resolve,
        ME.yes(),
        ME.deciding(DecisionKind::ChooseObject, 2),
        ME.picks(names::OUST),
        ME.has(Zone::Hand, names::OUST, 1),
        ME.has_cards(Zone::Library, 4),
        advance_to(3, TurnStep::PrecombatMain),
        ME.has(Zone::Hand, Prop::Artifact, 1),
    ]);

const SPELLBINDER: Scenario = Scenario::new("Spellbinder's card costs its owner {2} more")
    .hand(P0, &[names::ELITE_SPELLBINDER])
    .battlefield(P0, &[names::PLAINS; 3])
    .hand(P1, &[Prop::Artifact, names::ISLAND])
    .battlefield(P1, &[names::PLAINS; 3])
    .library(P1, &[names::ISLAND])
    .actions(&[
        ME.casts(names::ELITE_SPELLBINDER),
        Resolve,
        stack(1),
        Resolve,
        ME.yes(),
        THEM.has(Zone::Exile, Prop::Artifact, 1),
        THEM.has(Zone::Hand, Prop::Artifact, 0),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.deciding(DecisionKind::Priority, 4),
        THEM.casts(Prop::Artifact),
        THEM.tapped(names::PLAINS, 3),
        Resolve,
        THEM.controls(Prop::Artifact, 1),
    ]);

#[test]
fn generated_restricted_mana_scenarios_answer_the_spells_target() {
    let card = CARDS
        .get(names::WHITE_LOTUS_HIDEOUT)
        .expect("White Lotus Hideout is implemented");
    let generated = vellum_cards::derive::for_card(card);
    assert!(generated.failures.is_empty(), "{:?}", generated.failures);
    let casts: Vec<_> = generated
        .scenarios
        .iter()
        .filter(|scenario| scenario.name.contains("spend restricted Blue mana"))
        .collect();
    assert!(!casts.is_empty());
    for scenario in casts {
        assert!(
            matches!(
                scenario.actions.last(),
                Some(Action::Answer {
                    kind: DecisionKind::Target,
                    ..
                })
            ),
            "{:?}",
            scenario.actions
        );
    }
}

/// "Choose a nonartifact, nonland card name" offers no artifact's or land's name, though both
/// are in the game.
#[test]
fn a_nonartifact_nonland_name_offers_no_artifact_or_land() {
    const fn naming(name: &'static str) -> Scenario {
        const fn actions(name: &'static str) -> [Action; 4] {
            [
                ME.casts(names::LOST_LEGACY),
                ME.targets_player(THEM),
                Resolve,
                ME.names(name),
            ]
        }
        const ARTIFACT: [Action; 4] = actions(names::SOL_RING);
        const LAND: [Action; 4] = actions(names::SWAMP);
        const INSTANT: [Action; 4] = actions(names::UNSUMMON);
        let chosen: &[Action] = match name.as_bytes() {
            b"Sol Ring" => &ARTIFACT,
            b"Swamp" => &LAND,
            _ => &INSTANT,
        };
        Scenario::new("Lost Legacy naming")
            .battlefield(P0, &[names::SWAMP; 3])
            .hand(P0, &[names::LOST_LEGACY])
            .hand(P1, &[names::SOL_RING, names::UNSUMMON])
            .actions(chosen)
    }
    vellum_scenario::run(&CARDS, &naming(names::UNSUMMON)).unwrap();
    for forbidden in [names::SOL_RING, names::SWAMP] {
        let error = vellum_scenario::run(&CARDS, &naming(forbidden)).unwrap_err();
        assert!(error.to_string().contains(forbidden), "{error}");
    }
}
