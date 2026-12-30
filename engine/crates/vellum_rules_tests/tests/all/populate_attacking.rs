//! "Populate. The token enters tapped and attacking": the copy attacks what its controller
//! chooses among several opponents, and a player with no creature token creates nothing.
//!
//! Implements: none. Exercises CR 701.36 and CR 508.4.

use vellum_card::Effect;
use vellum_card::effect::build::you;
use vellum_card::prelude::{create_tokens, populate_attacking};
use vellum_kernel::format::Format;

use super::LAND;
use super::effects::resolve_large;
use super::events::{CARDS, DECK, INSECT};
use crate::facade::card::Ability;
use crate::facade::ids::Seat;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{AttackTarget, ObjectRef, TurnStep, Zone, ZoneKey};
use crate::facade::{Choice, GameTable, Large, Opt, Profile, Scratch, State};

/// An ability that does `effect`.
const fn does(effect: &'static Effect) -> Ability {
    Ability::activated(vellum_card::Cost::NONE).effect(effect)
}

static INSECT_TOKEN: Ability = does(&create_tokens(you(), &INSECT, 1));
static POPULATE: Ability = does(&populate_attacking());

/// A three-seat game in P0's declare attackers step, with a land of P0's on the battlefield to
/// be the source of abilities.
fn three_seats() -> (GameTable, State<Large>, Scratch<Large>, ObjectRef<Large>) {
    let decks = [DECK, DECK, DECK];
    let sideboards: [&[(u8, &str)]; 3] = [&[], &[], &[]];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 1, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::DeclareAttackers);
    let mut x = Scratch::<Large>::new();
    let cards =
        s.zone(ZoneKey::Of(Seat::P0, Zone::Library)) | s.zone(ZoneKey::Of(Seat::P0, Zone::Hand));
    let land = crate::fixture_slots(cards)
        .find(|&slot| s.definition_name(&t, slot) == LAND.name)
        .expect("a land");
    let reason = Reason::Effect;
    event::move_one(&mut s, &t, &mut x.events, land, Zone::Battlefield, reason).unwrap();
    let source = s.object_ref(land);
    (t, s, x, source)
}

/// [CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084): "If a creature is put onto
/// the battlefield attacking, its controller chooses which defending player ... it's attacking".
#[test]
fn a_populated_token_enters_tapped_and_attacking_the_player_chosen() {
    let (t, mut s, mut x, source) = three_seats();
    resolve_large(&t, &mut s, &mut x, source, &INSECT_TOKEN, |_| None);
    let original = s
        .battlefield()
        .iter()
        .copied()
        .find(|&slot| s.definition_name(&t, slot) == INSECT.name)
        .expect("an Insect");

    let chosen = Opt::<Large>::AttackPlayer(Seat::P2);
    resolve_large(&t, &mut s, &mut x, source, &POPULATE, |d| {
        (0..d.len())
            .map(|i| Choice(u16::try_from(i).unwrap()))
            .find(|&c| d.candidates.option(c) == Some(chosen))
    });

    let copies: Vec<_> = (s.battlefield().iter().copied())
        .filter(|&slot| slot != original && s.definition_name(&t, slot) == INSECT.name)
        .collect();
    let [copy] = copies[..] else {
        panic!("one copy, not {}", copies.len());
    };
    assert!(s.object(copy).is_tapped());
    assert_eq!(
        s.object(copy).attack_target(),
        Some(AttackTarget::Player(Seat::P2))
    );
    assert!(!s.object(original).is_tapped());
    assert!(!s.object(original).is_attacking());
}

/// [CR 701.36b](https://yawgatog.com/resources/magic-rules/#R70136b): "If you control no
/// creature tokens when instructed to populate, you won't create a token."
#[test]
fn populating_with_no_creature_token_does_nothing() {
    let (t, mut s, mut x, source) = three_seats();
    let before = s.battlefield().len();
    resolve_large(&t, &mut s, &mut x, source, &POPULATE, |_| None);
    assert_eq!(s.battlefield().len(), before);
}
