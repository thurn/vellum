//! "Exile [a permanent] until [another] leaves the battlefield"
//! ([`vellum_card::Bring::ExileUntilLeaves`]): which of the two the card is exiled with, and which
//! one's leaving returns it.

use vellum_card::effect::build::{exile_until_leaves, nth_target};

use super::effects::{A_CREATURE, does_to, game_with_source, resolve, zone_of};
use super::events::put;
use crate::Other as _;
use crate::facade::card::{Ability, SpecIx};
use crate::facade::replacement::event::{self, Reason};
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
