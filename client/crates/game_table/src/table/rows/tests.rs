//! Which attacking permanents share a pile.

use vellum_protocol::protocol::{Combat, DesignationView, ObjectId, ObjectView, Side, ZoneName};

use super::{Beneath, grouped};

/// A Human Knight token in `slot`, attacking the opponent unblocked.
fn knight(slot: u16) -> ObjectView {
    let mut object = ObjectView::neutral(ObjectId(slot), ZoneName::Battlefield, Side::OPPONENT);
    object.name = Some("Human Knight Token".to_owned());
    object.token = true;
    object.tapped = true;
    object.combat = Some(Combat::Attacking {
        planeswalker: None,
        player: None,
        target_departed: None,
        blocked: false,
    });
    object
}

/// The size of each pile `cards` gathers into, in row order.
fn pile_sizes(cards: &[ObjectView]) -> Vec<usize> {
    let row: Vec<&ObjectView> = cards.iter().collect();
    let beneath = Beneath::new(Vec::new(), &row);
    grouped((&row, &beneath), (None, None, Some(&[])))
        .piles()
        .map(<[_]>::len)
        .collect()
}

#[test]
fn identical_attacking_tokens_share_one_pile() {
    let knights: Vec<_> = (1..=6).map(knight).collect();
    assert_eq!(pile_sizes(&knights), [6]);
}

#[test]
fn a_blocked_or_damaged_attacker_leaves_the_pile() {
    let mut knights: Vec<_> = (1..=6).map(knight).collect();
    knights[2].combat = Some(Combat::Attacking {
        planeswalker: None,
        player: None,
        target_departed: None,
        blocked: true,
    });
    knights[4].damage = 1;
    assert_eq!(pile_sizes(&knights), [4, 1, 1]);
}

#[test]
fn attackers_and_blockers_do_not_pile_with_their_idle_twins() {
    let mut knights: Vec<_> = (1..=4).map(knight).collect();
    knights[1].combat = None;
    knights[2].combat = Some(Combat::Attacking {
        planeswalker: Some(ObjectId(40)),
        player: None,
        target_departed: None,
        blocked: false,
    });
    knights[3].combat = None;
    let mut blockers: Vec<_> = (5..=6).map(knight).collect();
    for blocker in &mut blockers {
        blocker.combat = Some(Combat::Blocking {
            attacker: Some(ObjectId(30)),
            additional: Vec::new(),
        });
    }
    knights.extend(blockers);
    // The attacker of the player, the two idle knights together, the attacker of the
    // planeswalker, and each blocker alone.
    assert_eq!(pile_sizes(&knights), [1, 2, 1, 1, 1]);
}

/// Two copies with different numbers of unused exhaust abilities wear different badges.
#[test]
fn copies_with_different_exhaust_abilities_left_do_not_pile() {
    let mut knights: Vec<_> = (1..=4).map(knight).collect();
    for (knight, left) in knights.iter_mut().zip([3, 2, 3]) {
        knight.designations = vec![DesignationView::Exhaust { left }];
    }
    assert_eq!(pile_sizes(&knights), [2, 1, 1]);
}

/// With two alike attackers, one may already have an effect that makes it assign no damage while
/// the other still deals its own.
#[test]
fn an_attacker_that_assigns_no_combat_damage_leaves_the_pile() {
    let mut knights: Vec<_> = (1..=3).map(knight).collect();
    knights[1].assigns_no_combat_damage = true;
    assert_eq!(pile_sizes(&knights), [2, 1]);
}
