//! Batched discard triggers ("Whenever you discard one or more cards") and
//! `Duration::UntilYourNextEndStep`.

use vellum_card::effect::build::{
    discard, exile, gain_life, hand_of, permit_cast, sequence, this, those, top_of_library, you,
};
use vellum_card::{
    Ability, Amount, CastTerms, CastingOption, Cost, CostPart, CounterKind, Duration, Effect, Face,
    Filter, ManaCost, Objects, Players, Subject, Trigger, TriggerEvent, Types,
};

use super::LAND;
use super::cast::{BEAR, Game, cast, index_of};
use crate::facade::card::CardDef;
use crate::facade::decision::Opt;
use crate::facade::profile::Breakpoint;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile};

/// "Whenever you discard one or more cards, put that many +1/+1 counters on this creature."
static MAKO: CardDef = vellum_card::definition::card(
    "Test Mako",
    &[Face {
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
    .cost(ManaCost::NONE)
    .types(Types::CREATURE)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You).batched()).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ),
    ])],
);

/// "Whenever you discard one or more nonland cards, put that many +1/+1
/// counters on this creature and return them to your hand."
static NONLANDS: CardDef = vellum_card::definition::card(
    "Test Nonlands",
    &[Face {
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
    .cost(ManaCost::NONE)
    .types(Types::CREATURE)
    .abilities(&[Ability::triggered(
        &Trigger::of(
            TriggerEvent::Discards,
            Subject::A(Filter::Not(&Filter::Types(Types::LAND))),
        )
        .whose(Players::You)
        .batched(),
    )
    .effect(&sequence(&[
        Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        },
        Effect::ReturnToHand(Objects::TriggeredOn),
    ]))])],
);

/// "Whenever you discard a card, you gain 1 life." (per-card discard trigger)
static PER_CARD: CardDef = vellum_card::definition::card(
    "Test Per Card",
    &[Face {
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
    .cost(ManaCost::NONE)
    .types(Types::CREATURE)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&gain_life(you(), 1))
    ])],
);

/// "You discard two cards."
static DISCARD_TWO: CardDef = vellum_card::definition::card(
    "Test Discard Two",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&discard(you(), 2))])],
);

/// "You discard your hand."
static DISCARD_HAND: CardDef = vellum_card::definition::card(
    "Test Discard Hand",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::Discard {
            player: Players::You,
            count: Amount::Count(&hand_of(&Players::You)),
        })])],
);

/// "Discard a card: You gain 1 life." (discard as an activation cost)
static DISCARD_COST: CardDef = vellum_card::definition::card(
    "Test Discard Cost",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
                .effect(&gain_life(you(), 1)),
        ])],
);

/// A card with madness {0}.
static MADNESS_CARD: CardDef = vellum_card::definition::card(
    "Test Madness",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .casting(&[CastingOption::Madness(ManaCost::NONE)])
        .abilities(&[
            Ability::madness(),
            Ability::spell().effect(&gain_life(you(), 1)),
        ])],
);

/// "Exile the top card of your library. You may play that card until your next end step."
/// Instant speed so it can be cast during your main phase or during your end step.
static IMPULSE: CardDef = vellum_card::definition::card(
    "Test Impulse",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
        ]))])],
);

/// "Whenever you discard one or more cards, exile the top card of your library. You may play
/// that card until your next end step." (wording check)
static INTI_LIKE: CardDef = vellum_card::definition::card(
    "Test Inti",
    &[Face {
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }
    .cost(ManaCost::NONE)
    .types(Types::CREATURE)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You).batched()).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &MAKO,
    &PER_CARD,
    &DISCARD_TWO,
    &DISCARD_HAND,
    &DISCARD_COST,
    &MADNESS_CARD,
    &IMPULSE,
    &INTI_LIKE,
    &NONLANDS,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (4, BEAR.name),
    (4, MAKO.name),
    (4, PER_CARD.name),
    (4, DISCARD_TWO.name),
    (4, DISCARD_HAND.name),
    (4, DISCARD_COST.name),
    (4, MADNESS_CARD.name),
    (4, IMPULSE.name),
    (4, NONLANDS.name),
];

fn clear_hand(g: &mut Game, player: crate::facade::ids::Seat) {
    let hand =
        g.s.zone(crate::facade::state::ZoneKey::Of(player, Zone::Hand));
    for slot in crate::fixture_slots(hand) {
        g.s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            slot,
            Zone::Library,
            crate::facade::zone::Place::Top,
        )
        .unwrap();
    }
}

fn advance_to_step(g: &mut Game, target_turn: u16, step: TurnStep) {
    g.s.set_profile(Profile {
        breakpoint: Some(Breakpoint {
            turn: target_turn,
            step,
        }),
        ..Profile::EXACT
    });
    loop {
        g.decide();
        if g.s.turn().number() == target_turn && g.s.turn().step() == step {
            break;
        }
        assert!(
            g.s.turn().number() <= target_turn,
            "overshot turn {target_turn} {step:?}, now at turn {} {:?}",
            g.s.turn().number(),
            g.s.turn().step(),
        );
        g.choose(Choice(0));
    }
}

#[test]
fn wording_matches_oracle() {
    assert_eq!(
        vellum_card_text::render_ability_of(
            &MAKO,
            vellum_card::FaceIx::FRONT,
            &MAKO.faces[0].abilities[0]
        ),
        "Whenever you discard one or more cards, put that many +1/+1 counters on this creature."
    );
    assert_eq!(
        vellum_card_text::render_ability_of(
            &INTI_LIKE,
            vellum_card::FaceIx::FRONT,
            &INTI_LIKE.faces[0].abilities[0],
        ),
        "Whenever you discard one or more cards, exile the top card of your library. You may play that card until your next end step."
    );
}

#[test]
fn discard_two_instruction_triggers_once_with_amount_two() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let mako = g.give(g.me, MAKO.name, Zone::Battlefield);
    let me = g.me;
    clear_hand(&mut g, me);
    let spell = g.give(me, DISCARD_TWO.name, Zone::Hand);
    let _c1 = g.give(me, LAND.name, Zone::Hand);
    let _c2 = g.give(me, BEAR.name, Zone::Hand);
    let _c3 = g.give(me, IMPULSE.name, Zone::Hand);

    g.pick(cast(spell));
    // Both players pass priority on DISCARD_TWO.
    g.choose(Choice(0));
    g.choose(Choice(0));
    // Choose 2 cards to discard.
    assert_eq!(g.decide().kind, DecisionKind::ChooseObject);
    g.choose(Choice(0));
    assert_eq!(g.decide().kind, DecisionKind::ChooseObject);
    g.choose(Choice(0));

    // Exactly one batched discard trigger on the stack.
    assert_eq!(g.s.stack().len(), 1);
    while !g.s.stack().is_empty() {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.counters_of(mako, CounterKind::PlusOne), 2);
}

#[test]
fn discard_hand_of_three_triggers_once_with_amount_three() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let mako = g.give(g.me, MAKO.name, Zone::Battlefield);
    // Clear starting hand, then give 3 lands + DISCARD_HAND.
    let me = g.me;
    clear_hand(&mut g, me);
    let spell = g.give(g.me, DISCARD_HAND.name, Zone::Hand);
    for _ in 0..3 {
        g.give(g.me, LAND.name, Zone::Hand);
    }

    g.pick(cast(spell));
    // Pass priority to resolve DISCARD_HAND.
    g.choose(Choice(0));
    g.choose(Choice(0));

    assert_eq!(g.s.stack().len(), 1);
    while !g.s.stack().is_empty() {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.counters_of(mako, CounterKind::PlusOne), 3);
}

#[test]
fn cleanup_discards_of_two_cards_triggers_once_after_second() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let mako = g.give(g.me, MAKO.name, Zone::Battlefield);
    let me = g.me;
    clear_hand(&mut g, me);
    // Bring hand to 9 cards with distinct names so each discard is a separate decision.
    g.give(me, BEAR.name, Zone::Hand);
    g.give(me, IMPULSE.name, Zone::Hand);
    while g.s.hand_size(me) < 9 {
        g.give(me, LAND.name, Zone::Hand);
    }
    assert_eq!(g.s.hand_size(me), 9);

    // Advance into cleanup: first discard choice.
    while g.decide().kind != DecisionKind::ChooseObject {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.turn().step(), TurnStep::Cleanup);
    g.choose(Choice(0));
    // Still 1 card over maximum hand size, no trigger on the stack yet.
    assert_eq!(g.s.stack().len(), 0);
    assert_eq!(g.decide().kind, DecisionKind::ChooseObject);
    g.choose(Choice(0));

    // After the second discard, one batched trigger is on the stack.
    assert_eq!(g.s.stack().len(), 1);
    while !g.s.stack().is_empty() {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.counters_of(mako, CounterKind::PlusOne), 2);
}

#[test]
fn discard_cost_triggers_once() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let mako = g.give(g.me, MAKO.name, Zone::Battlefield);
    let outlet = g.give(g.me, DISCARD_COST.name, Zone::Battlefield);
    let me = g.me;
    clear_hand(&mut g, me);
    g.give(me, LAND.name, Zone::Hand);
    g.give(me, BEAR.name, Zone::Hand);

    g.pick(Opt::Activate {
        slot: outlet,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    // Choose card to discard as cost.
    assert_eq!(g.decide().kind, DecisionKind::ChooseObject);
    g.choose(Choice(0));

    // Stack has the activated ability + 1 Mako trigger on top.
    assert_eq!(g.s.stack().len(), 2);
    while !g.s.stack().is_empty() {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.counters_of(mako, CounterKind::PlusOne), 1);
}

#[test]
fn opponent_discard_does_not_trigger_you() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let mako = g.give(g.me, MAKO.name, Zone::Battlefield);
    let opp = g.them;
    g.main(opp);
    clear_hand(&mut g, opp);
    let spell = g.give(opp, DISCARD_TWO.name, Zone::Hand);
    g.give(opp, LAND.name, Zone::Hand);
    g.give(opp, BEAR.name, Zone::Hand);
    g.give(opp, IMPULSE.name, Zone::Hand);

    g.pick(cast(spell));
    g.choose(Choice(0));
    g.choose(Choice(0));
    assert_eq!(g.decide().kind, DecisionKind::ChooseObject);
    g.choose(Choice(0));
    assert_eq!(g.decide().kind, DecisionKind::ChooseObject);
    g.choose(Choice(0));

    assert_eq!(g.s.stack().len(), 0);
    assert_eq!(g.s.counters_of(mako, CounterKind::PlusOne), 0);
}

#[test]
fn madness_card_discarded_counts_in_batch() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let mako = g.give(g.me, MAKO.name, Zone::Battlefield);
    // Clear hand so only MADNESS_CARD and DISCARD_HAND are in hand.
    let me = g.me;
    clear_hand(&mut g, me);
    let spell = g.give(g.me, DISCARD_HAND.name, Zone::Hand);
    let _madness = g.give(g.me, MADNESS_CARD.name, Zone::Hand);

    g.pick(cast(spell));
    g.choose(Choice(0));
    g.choose(Choice(0));
    // Order and resolve triggers (madness trigger + Mako trigger).
    while !g.s.stack().is_empty() || g.decide().kind != DecisionKind::Priority {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.counters_of(mako, CounterKind::PlusOne), 1);
}

#[test]
fn discarding_zero_cards_from_empty_hand_raises_no_trigger() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let mako = g.give(g.me, MAKO.name, Zone::Battlefield);
    let me = g.me;
    clear_hand(&mut g, me);
    let spell = g.give(g.me, DISCARD_TWO.name, Zone::Hand);

    g.pick(cast(spell));
    g.choose(Choice(0));
    g.choose(Choice(0));

    assert_eq!(g.s.stack().len(), 0);
    assert_eq!(g.s.counters_of(mako, CounterKind::PlusOne), 0);
}

#[test]
fn per_card_discard_trigger_still_fires_once_per_card_beside_batched() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let mako = g.give(g.me, MAKO.name, Zone::Battlefield);
    let _per_card = g.give(g.me, PER_CARD.name, Zone::Battlefield);
    let spell = g.give(g.me, DISCARD_TWO.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Hand);

    let life_before = g.s.player(g.me).life();
    g.pick(cast(spell));
    g.choose(Choice(0));
    g.choose(Choice(0));
    g.choose(Choice(0));
    g.choose(Choice(0));

    // Order waiting triggers / resolve all: 2 per-card triggers + 1 batched trigger.
    while !g.s.stack().is_empty() || g.decide().kind == DecisionKind::TriggerOrder {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.counters_of(mako, CounterKind::PlusOne), 2);
    assert_eq!(g.s.player(g.me).life(), life_before + 2);
}

#[test]
fn until_your_next_end_step_expires_at_end_step_and_persists_if_created_in_end_step() {
    // Part 1: exiled during precombat main -> playable in postcombat main, NOT in end step.
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let exiled_card = g.give(g.me, MAKO.name, Zone::Library);
    let impulse = g.give(g.me, IMPULSE.name, Zone::Hand);
    g.pick(cast(impulse));
    while !g.s.stack().is_empty() {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.object(exiled_card).zone(), Zone::Exile);

    // Still playable in postcombat main of turn 1.
    advance_to_step(&mut g, 1, TurnStep::PostcombatMain);
    let d = g.decide();
    assert!(
        index_of(&d, cast(exiled_card)).is_some(),
        "expected {exiled_card:?} castable in turn {} {:?} (active {:?}): {d:?}",
        g.s.turn().number(),
        g.s.turn().step(),
        g.s.turn().active(),
    );

    // Not playable once your end step begins.
    advance_to_step(&mut g, 1, TurnStep::End);
    let d = g.decide();
    assert!(
        index_of(&d, cast(exiled_card)).is_none(),
        "expected {exiled_card:?} NOT castable in turn {} {:?}: {d:?}",
        g.s.turn().number(),
        g.s.turn().step(),
    );

    // Part 2: exiled during your end step -> lasts through opponent's turn and your next main
    // phase, and expires at your NEXT end step (turn 3).
    let exiled_card2 = g.give(g.me, MAKO.name, Zone::Library);
    let impulse2 = g.give(g.me, IMPULSE.name, Zone::Hand);
    g.pick(cast(impulse2));
    while !g.s.stack().is_empty() {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.object(exiled_card2).zone(), Zone::Exile);

    // Playable in your next precombat main (turn 3).
    advance_to_step(&mut g, 3, TurnStep::PrecombatMain);
    let d = g.decide();
    assert!(
        index_of(&d, cast(exiled_card2)).is_some(),
        "expected {exiled_card2:?} castable in turn {} {:?} (active {:?}): {d:?}",
        g.s.turn().number(),
        g.s.turn().step(),
        g.s.turn().active(),
    );

    // Expired when your next end step (turn 3) begins.
    advance_to_step(&mut g, 3, TurnStep::End);
    let d = g.decide();
    assert!(
        index_of(&d, cast(exiled_card2)).is_none(),
        "expected {exiled_card2:?} NOT castable in turn {} {:?}: {d:?}",
        g.s.turn().number(),
        g.s.turn().step(),
    );
}

/// "One or more nonland cards" counts and names the nonland cards alone, wherever the discard put
/// them: one with madness was discarded into exile.
#[test]
fn a_filtered_batch_counts_and_names_only_the_cards_it_is_about() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let watcher = g.give(g.me, NONLANDS.name, Zone::Battlefield);
    let me = g.me;
    clear_hand(&mut g, me);
    let bear = g.give(me, BEAR.name, Zone::Hand);
    let mad = g.give(me, MADNESS_CARD.name, Zone::Hand);
    let land = g.give(me, LAND.name, Zone::Hand);
    let spell = g.give(me, DISCARD_HAND.name, Zone::Hand);
    g.pick(cast(spell));
    while g.s.counters_of(watcher, CounterKind::PlusOne) == 0 {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.counters_of(watcher, CounterKind::PlusOne), 2);
    assert_eq!(g.s.object(bear).zone(), Zone::Hand);
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);
    // Its own madness ability may have moved it from exile first.
    assert_ne!(g.s.object(mad).zone(), Zone::Library);
}

/// A batch of lands alone is no discard of a nonland card.
#[test]
fn a_filtered_batch_ignores_cards_it_is_not_about() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, NONLANDS.name, Zone::Battlefield);
    let me = g.me;
    clear_hand(&mut g, me);
    g.give(me, LAND.name, Zone::Hand);
    g.give(me, LAND.name, Zone::Hand);
    let spell = g.give(me, DISCARD_HAND.name, Zone::Hand);
    g.pick(cast(spell));
    g.choose(Choice(0));
    g.choose(Choice(0));
    assert_eq!(g.s.stack().len(), 0);
}
