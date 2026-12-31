//! "Starting with you, each player votes for a [permanent]. Exile each permanent with the most votes or
//! tied for most votes." ([`ChoiceEffect::VoteForOne`]): who votes when, for what, and what is exiled
//! ([CR 701.38a](https://yawgatog.com/resources/magic-rules/#R70138a)).

use vellum_card::prelude::*;
use vellum_kernel::event::{Event, Sink};

use super::LAND;
use super::cast::Game;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile, paused_events};

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);
static ELK: CardDef = card(
    "Test Elk",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(3, 3)],
);
static RELIC: CardDef = card(
    "Test Relic",
    &[Face::EMPTY.cost(ManaCost::NONE).types(Types::ARTIFACT)],
);
static SOLDIER: CardDef = card(
    "Test Soldier",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);

/// "{0}: Starting with you, each player votes for an artifact or creature card in your graveyard.
/// Draw a card, then return each card with the most votes or tied for most votes to your hand."
static CARD_BALLOT: CardDef = card(
    "Test Card Ballot",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::vote_for_cards(
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                &sequence(&[draw(you(), 1), return_to_hand(Objects::VoteLeaders)]),
            )),
        ])],
);

const THEIR_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

/// "{0}: Starting with you, each player votes for a creature you don't control. Exile each permanent
/// with the most votes or tied for most votes."
static JUDGE: CardDef = card(
    "Test Judge",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::vote_for_one(permanents(THEIR_CREATURES)),
            exile(those()),
        ]))])],
);

/// "{0}: Each opponent creates three soldiers."
static MUSTER: CardDef = card(
    "Test Muster",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&create_tokens(
            Players::EachOpponent,
            &SOLDIER,
            3,
        ))])],
)
.creating(&[&SOLDIER]);

/// "{0}: Each player secretly votes for up to one creature, then those votes are revealed. If no
/// creature got votes, each player draws a card. Otherwise, destroy each creature with the most
/// votes or tied for most votes."
static SECRET_BALLOT: CardDef = card(
    "Test Secret Ballot",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::secret_creature_vote(),
            if_else(
                Condition::Not(&Condition::Did),
                &draw(each_player(), 1),
                &destroy(those()),
            ),
        ]))])],
);

/// "While voting, you may vote an additional time."
static SPEAKER: CardDef = card(
    "Test Object Speaker",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MayVoteAgain,
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &ELK,
    &RELIC,
    &JUDGE,
    &MUSTER,
    &SOLDIER,
    &SECRET_BALLOT,
    &SPEAKER,
    &CARD_BALLOT,
]);
const DECK: &[(u8, &str)] = &[
    (16, LAND.name),
    (2, SPEAKER.name),
    (3, BEAR.name),
    (3, ELK.name),
    (3, RELIC.name),
    (2, JUDGE.name),
    (2, MUSTER.name),
    (2, SECRET_BALLOT.name),
    (2, CARD_BALLOT.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    g
}

fn activate(g: &mut Game, slot: Slot) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
}

/// How many creatures `g.them` controls.
fn their_creatures(g: &Game) -> u64 {
    let theirs = (g.s.permanents().slots()).filter(|slot| {
        g.s.controller(slot) == g.them
            && ![LAND.name, JUDGE.name, MUSTER.name].contains(&g.s.definition_name(&g.t, slot))
    });
    g.s.each_token(theirs).count()
}

#[test]
fn a_split_vote_exiles_both_and_a_shared_one_exiles_one() {
    for shared in [false, true] {
        let mut g = game();
        let judge = g.give(g.me, JUDGE.name, Zone::Battlefield);
        let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
        let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
        let elk = g.give(g.them, ELK.name, Zone::Battlefield);
        activate(&mut g, judge);
        let first = g.current();
        assert_eq!(
            (first.kind, first.player),
            (DecisionKind::ChooseObject, g.me)
        );
        assert_eq!(first.len(), 2, "no creature of the controller's: {first:?}");
        g.pick_object(bear);
        // The other player votes for one of their own, which the controller doesn't control.
        assert_eq!(g.current().player, g.them);
        assert_eq!(g.current().len(), 2);
        g.pick_object(if shared { bear } else { elk });
        assert_eq!(g.s.object(bear).zone(), Zone::Exile);
        let spared = if shared {
            Zone::Battlefield
        } else {
            Zone::Exile
        };
        assert_eq!(g.s.object(elk).zone(), spared);
        assert_eq!(g.s.object(mine).zone(), Zone::Battlefield);
    }
}

/// Three tokens that are alike are one answer until one has a vote. The next player adds to its votes or
/// votes for a twin.
#[test]
fn a_twin_of_the_token_voted_for_is_another_vote() {
    let mut left = Vec::new();
    for answer in [0, 1] {
        let mut g = game();
        let judge = g.give(g.me, JUDGE.name, Zone::Battlefield);
        let muster = g.give(g.me, MUSTER.name, Zone::Battlefield);
        activate(&mut g, muster);
        assert_eq!(their_creatures(&g), 3);
        activate(&mut g, judge);
        let d = g.current();
        assert_eq!(d.player, g.them, "the first vote had one answer: {d:?}");
        assert_eq!(d.len(), 2, "the token voted for, or a twin: {d:?}");
        g.choose(Choice(answer));
        left.push(their_creatures(&g));
    }
    left.sort_unstable();
    assert_eq!(left, [1, 2]);
}

#[test]
fn nobody_votes_where_there_is_nothing_to_vote_for() {
    let mut g = game();
    let judge = g.give(g.me, JUDGE.name, Zone::Battlefield);
    let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
    activate(&mut g, judge);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.object(mine).zone(), Zone::Battlefield);
}

#[test]
fn secret_vote_destroys_ties_and_draws_only_when_nobody_votes() {
    // Tied 1-1 vote destroys both creatures together and nobody draws.
    let mut g = game();
    let ballot = g.give(g.me, SECRET_BALLOT.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let elk = g.give(g.them, ELK.name, Zone::Battlefield);
    let hand_before = (g.s.hand_size(g.me), g.s.hand_size(g.them));
    activate(&mut g, ballot);
    let first = g.current();
    assert_eq!(
        (first.kind, first.player, first.prompt.purpose),
        (DecisionKind::ChooseUpTo, g.me, Purpose::Choose)
    );
    assert_eq!(first.candidates.option(Choice(0)), Some(Opt::Done));
    g.pick(Opt::Object(bear));
    let second = g.current();
    assert_eq!(
        (second.kind, second.player, second.prompt.purpose),
        (DecisionKind::ChooseUpTo, g.them, Purpose::Choose)
    );
    g.pick(Opt::Object(elk));
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(elk).zone(), Zone::Graveyard);
    assert_eq!((g.s.hand_size(g.me), g.s.hand_size(g.them)), hand_before);

    // Both players abstain (Submit 0 / Opt::Done): nothing destroyed, each player draws one.
    let mut g = game();
    let ballot = g.give(g.me, SECRET_BALLOT.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let hand_before = (g.s.hand_size(g.me), g.s.hand_size(g.them));
    activate(&mut g, ballot);
    g.pick(Opt::Done);
    g.pick(Opt::Done);
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
    assert_eq!(g.s.hand_size(g.me), hand_before.0 + 1);
    assert_eq!(g.s.hand_size(g.them), hand_before.1 + 1);
}

#[test]
fn secret_vote_with_no_creatures_draws_without_asking() {
    let mut g = game();
    let ballot = g.give(g.me, SECRET_BALLOT.name, Zone::Battlefield);
    let hand_before = (g.s.hand_size(g.me), g.s.hand_size(g.them));
    activate(&mut g, ballot);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.hand_size(g.me), hand_before.0 + 1);
    assert_eq!(g.s.hand_size(g.them), hand_before.1 + 1);
}

#[test]
fn secret_vote_hides_earlier_selection_until_reveal() {
    let mut g = game();
    let ballot = g.give(g.me, SECRET_BALLOT.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let elk = g.give(g.them, ELK.name, Zone::Battlefield);
    activate(&mut g, ballot);
    // First player votes for bear; second player has not voted yet.
    g.pick(Opt::Object(bear));
    assert_eq!(g.current().player, g.them);
    // Determinizing for the second player redraws the first player's recorded vote across seeds.
    let observation = vellum_kernel::Observation::new(&g.s, g.them);
    let mut rng = vellum_kernel::rng::SplitMix64::new(17);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..40 {
        let world = observation.determinize(&g.t, &mut rng);
        if let vellum_kernel::state::Pending::Resolving(paused) = world.pending() {
            seen.insert(paused.record.as_slice()[0]);
        }
    }
    assert!(
        seen.len() > 1,
        "determinizing for the second voter must hide the first vote: {seen:?}"
    );
    // After the second player abstains, bear is destroyed and elk survives.
    g.pick(Opt::Done);
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(elk).zone(), Zone::Battlefield);
}

/// Whether the additional vote goes to the same creature, to another or to none, and in a secret
/// vote too (see CR 701.38d).
#[test]
fn an_additional_vote_for_an_object_counts_with_the_first() {
    for secret in [false, true] {
        for again in [Some(true), Some(false), None] {
            let mut g = game();
            let name = if secret {
                SECRET_BALLOT.name
            } else {
                JUDGE.name
            };
            let source = g.give(g.me, name, Zone::Battlefield);
            g.give(g.me, SPEAKER.name, Zone::Battlefield);
            let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
            let elk = g.give(g.them, ELK.name, Zone::Battlefield);
            activate(&mut g, source);
            let votes = |g: &mut Game, slot| {
                if secret {
                    g.pick(Opt::Object(slot));
                } else {
                    g.pick_object(slot);
                }
            };
            votes(&mut g, bear);
            assert_eq!(
                (g.current().player, g.current().kind),
                (g.me, DecisionKind::ChooseUpTo)
            );
            g.pick(again.map_or(Opt::Done, |same| Opt::Object(if same { bear } else { elk })));
            assert_eq!(g.current().player, g.them);
            votes(&mut g, elk);
            let left = |slot| g.s.object(slot).zone() != Zone::Battlefield;
            // Two against one, one against two, and one each.
            let expected = match again {
                Some(true) => (true, false),
                Some(false) => (false, true),
                None => (true, true),
            };
            assert_eq!((left(bear), left(elk)), expected, "{secret} {again:?}");
        }
    }
}

#[test]
fn vote_for_cards_preserves_leaders_through_nested_effects_and_handles_empty_graveyard() {
    // Empty graveyard (only a non-matching land) asks nobody and still runs `then` (draws 1).
    let mut g = game();
    let ballot = g.give(g.me, CARD_BALLOT.name, Zone::Battlefield);
    let land = g.give(g.me, LAND.name, Zone::Graveyard);
    let hand_before = g.s.hand_size(g.me);
    activate(&mut g, ballot);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.hand_size(g.me), hand_before + 1);
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);

    let public_vote = |event| match event {
        Event::Voted { player, option } => Some((player, option)),
        _ => None,
    };
    let votes_at_prompt = |g: &mut Game| {
        paused_events(&g.s, &g.t, &mut g.x)
            .into_iter()
            .filter_map(|tagged| public_vote(tagged.event))
            .collect::<Vec<_>>()
    };

    // Duel: split vote returns both leaders at once after the nested draw; shared vote returns one.
    for shared in [false, true] {
        let mut g = game();
        g.x.events = Sink::recording();
        let ballot = g.give(g.me, CARD_BALLOT.name, Zone::Battlefield);
        let bear = g.give(g.me, BEAR.name, Zone::Graveyard);
        let elk = g.give(g.me, ELK.name, Zone::Graveyard);
        let relic = g.give(g.me, RELIC.name, Zone::Graveyard);
        let hand_before = g.s.hand_size(g.me);
        activate(&mut g, ballot);
        assert_eq!(
            (g.current().kind, g.current().player),
            (DecisionKind::ChooseObject, g.me)
        );
        assert!(votes_at_prompt(&mut g).is_empty());
        g.pick_object(bear);
        assert_eq!(g.current().player, g.them);
        assert_eq!(votes_at_prompt(&mut g), [(g.me, BEAR.name)]);
        g.pick_object(if shared { bear } else { elk });
        let second_vote = if shared { BEAR.name } else { ELK.name };
        let completed_votes: Vec<_> = g.x.events.drain().filter_map(public_vote).collect();
        assert_eq!(completed_votes, [(g.me, BEAR.name), (g.them, second_vote)]);
        assert_eq!(g.s.object(bear).zone(), Zone::Hand);
        assert_eq!(
            g.s.object(elk).zone(),
            if shared { Zone::Graveyard } else { Zone::Hand }
        );
        assert_eq!(g.s.object(relic).zone(), Zone::Graveyard);
        assert_eq!(
            g.s.hand_size(g.me),
            hand_before + 1 + if shared { 1 } else { 2 }
        );
    }
}

#[test]
fn vote_for_cards_distinguishes_duplicate_copies_by_vote_tally() {
    let mut returned = Vec::new();
    for answer in [0, 1] {
        let mut g = game();
        let ballot = g.give(g.me, CARD_BALLOT.name, Zone::Battlefield);
        let bear_a = g.give(g.me, BEAR.name, Zone::Graveyard);
        let bear_b = g.give(g.me, BEAR.name, Zone::Graveyard);
        activate(&mut g, ballot);
        // Before any vote, two identical copies collapse to one forced answer for `g.me`.
        // Once one copy has a vote, `g.them` sees both the voted copy and its unvoted twin.
        assert_eq!(g.current().player, g.them);
        assert_eq!(g.current().len(), 2);
        g.choose(Choice(answer));
        let in_hand = [bear_a, bear_b]
            .into_iter()
            .filter(|&slot| g.s.object(slot).zone() == Zone::Hand)
            .count();
        returned.push(in_hand);
    }
    returned.sort_unstable();
    assert_eq!(returned, [1, 2]);
}
