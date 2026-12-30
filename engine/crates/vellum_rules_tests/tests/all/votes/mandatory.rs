//! "While voting, you get an additional vote." ([`Governed::VotesAgain`]): the extra vote can't be
//! declined, and adds to those a player may decline
//! ([CR 701.38d](https://yawgatog.com/resources/magic-rules/#R70138d)).

use super::*;

/// The extra vote comes straight after the first, before the optional one and the next player's,
/// and two permanents give two. A state dealt for another player hides each of them.
#[test]
fn extra_votes_that_must_be_cast_come_before_those_that_may_be_declined() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    g.give(me, SPEAKER.name, Zone::Battlefield);
    g.give(me, DELEGATE.name, Zone::Battlefield);
    g.give(me, DELEGATE.name, Zone::Battlefield);
    ballot(&mut g, me);
    for answer in [0, 1, 1] {
        votes(&mut g, me, false, Some(answer));
    }
    votes(&mut g, me, true, None);
    let any = |answers: usize| (0..answers).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(dealt(&g, them), [any(3), any(3), any(3), any(4)]);
    votes(&mut g, them, false, Some(2));
    assert_eq!(g.current().prompt.purpose, Purpose::Priority);
}

/// The player who chooses every vote is asked for each vote that must be cast, and its caster is
/// asked only whether they take the optional one. A state dealt for another player counts both.
#[test]
fn a_chooser_is_asked_for_every_vote_that_must_be_cast() {
    for taken in [true, false] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        g.main(me);
        g.give(them, DELEGATE.name, Zone::Battlefield);
        g.give(them, SPEAKER.name, Zone::Battlefield);
        resolves(&mut g, me, &PUPPETEER);
        let before = g.s.player(me).life();
        ballot(&mut g, me);
        takes_another(&mut g, them, taken);
        votes_for(&mut g, me, me, 0);
        votes_for(&mut g, me, them, 1);
        votes_for(&mut g, me, them, 1);
        if taken {
            // The yes is public, and the three votes before this one are hidden from `them`.
            let any = |answers: usize| (0..answers).collect::<std::collections::BTreeSet<_>>();
            assert_eq!(dealt(&g, them)[1..], [any(3), any(3), any(3)]);
            votes_for(&mut g, me, them, 0);
        }
        // The Ballot gains 1 for each first vote and 1 for each second one.
        let gained = if taken { 4 } else { 3 };
        assert_eq!(g.s.player(me).life(), before + gained);
    }
}
