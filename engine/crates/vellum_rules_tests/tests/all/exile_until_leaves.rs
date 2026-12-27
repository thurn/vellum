//! "Exile [a permanent] until [another] leaves the battlefield"
//! ([`vellum_card::Bring::ExileUntilLeaves`]): which of the two the card is exiled with, and which
//! one's leaving returns it. Also that a token exiled so, or for good, is no card exiled with
//! anything.

use vellum_card::effect::build::{
    exile_linked, exile_until_leaves, exile_until_this_leaves, nth_target, permanents, sequence,
    you,
};
use vellum_card::{Amount, Effect, Filter, Objects, Types};

use super::effects::{A_CREATURE, does_to, game_with_source, resolve, zone_of};
use super::events::{INSECT, create_tokens, put, with_game};
use crate::Other as _;
use crate::facade::card::{Ability, SpecIx};
use crate::facade::replacement::event::{self, Reason, TokenEntry};
use crate::facade::state::{Target, Zone};

#[test]
fn a_card_exiled_until_another_permanent_leaves_is_exiled_with_the_source() {
    // The cards an ability exiles are "exiled with" its source (CR 607.2a), though another
    // permanent decides when they return (CR 610.3).
    static HOLE: Ability = does_to(
        &[A_CREATURE, A_CREATURE],
        &exile_until_leaves(nth_target(0), nth_target(1)),
    );
    let (t, mut s, mut x, p, source) = game_with_source();
    let [theirs, anchor] = [p.other(), p].map(|owner| put(&t, &mut s, &mut x, owner, "Test Bear"));
    let targets = [theirs, anchor]
        .map(|bear| s.object_ref(bear))
        .into_iter()
        .enumerate()
        .map(|(i, bear)| Target::object(SpecIx::new(i.try_into().unwrap()), bear))
        .collect::<Vec<_>>();
    assert!(resolve(&t, &mut s, &mut x, source, &HOLE, &targets, &[]).is_none());
    assert_eq!(zone_of(&s, theirs), Zone::Exile);
    let anchored = s.object_ref(anchor);
    assert!(s.exiled_with(&t, source).contains(theirs));
    assert!(!s.exiled_with(&t, anchored).contains(theirs));
    let to = Zone::Graveyard;
    event::move_one(&mut s, &t, &mut x.events, source.slot, to, Reason::Effect).unwrap();
    assert_eq!(zone_of(&s, theirs), Zone::Exile);
    event::move_one(&mut s, &t, &mut x.events, anchor, to, Reason::Effect).unwrap();
    assert_eq!(zone_of(&s, theirs), Zone::Battlefield);
}

/// An exiled token stays in exile until state-based actions are next checked, and an ability that
/// exiles creatures and then counts the cards exiled with its source must not count it: a token
/// isn't a card (see CR 111.6).
#[test]
fn a_token_is_not_among_the_cards_exiled_with_a_permanent_in_the_same_resolution() {
    const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));
    const GAIN_FOR_EACH: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Count(&Objects::ExiledWithThis),
    };
    static FOR_GOOD: Ability = does_to(&[], &sequence(&[exile_linked(CREATURES), GAIN_FOR_EACH]));
    static UNTIL: Ability = does_to(
        &[],
        &sequence(&[exile_until_this_leaves(CREATURES), GAIN_FOR_EACH]),
    );
    for ability in [&FOR_GOOD, &UNTIL] {
        let (t, mut s, mut x, p, source) = game_with_source();
        let bear = put(&t, &mut s, &mut x, p.other(), "Test Bear");
        with_game(&t, &mut s, &mut x, source.slot, |game, resolution| {
            create_tokens(game, resolution, &INSECT, 2, TokenEntry::default());
        });
        let before = s.player(p).life();
        assert!(resolve(&t, &mut s, &mut x, source, ability, &[], &[]).is_none());
        assert_eq!(zone_of(&s, bear), Zone::Exile);
        assert_eq!(s.player(p).life(), before + 1);
    }
}
