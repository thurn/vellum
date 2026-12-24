//! Tests of the urgent tickets that go ahead of the groups' shares, through [`order`].

use super::tests::{id, ticket};
use super::*;
use crate::shares::{self, EpicDemand};

fn stages(ready: &[ReadyTicket], order: &[Group]) -> Vec<(String, Stage)> {
    super::order(ready, order, None)
        .into_iter()
        .map(|(t, stage)| (t.id.to_string(), stage))
        .collect()
}

fn urgent(name: &str, epic: Option<&str>, since: Option<i64>) -> ReadyTicket {
    let mut urgent = ticket(name, epic);
    urgent.allocation = shares::URGENT_TICKET_ALLOCATION;
    urgent.ahead_since = since.map(Timestamp::from_millis);
    urgent
}

#[test]
fn urgent_tickets_go_before_the_heaviest_epic_longest_ready_first() {
    let heavy = Group::Epic(id("Eset"));
    let demand = |epic: Group, allocation| EpicDemand {
        epic,
        allocation: Some(allocation),
        max_workers: None,
        ready: 2,
        held: 0,
    };
    let order = shares::epic_order(&[demand(heavy, 8000), demand(Group::General, 1)]);
    let ready = [
        ticket("Tcard", Some("Eset")),
        urgent("Tchild", Some("Eset"), None),
        urgent("Tnew", None, Some(20)),
        urgent("Told", None, Some(10)),
        urgent("Tover", None, None),
        ticket("Tloose", None),
    ];
    assert_eq!(
        stages(&ready, &order),
        [
            ("Told".to_owned(), Stage::Urgent),
            ("Tnew".to_owned(), Stage::Urgent),
            ("Tchild".to_owned(), Stage::Group),
            ("Tcard".to_owned(), Stage::Group),
            ("Tover".to_owned(), Stage::Group),
            ("Tloose".to_owned(), Stage::Group),
        ]
    );
}

#[test]
fn being_urgent_does_not_lift_a_groups_cap() {
    let ready = [urgent("Tcapped", Some("Ecap"), Some(1))];
    assert_eq!(stages(&ready, &[Group::General]), []);
}

#[test]
fn urgent_tickets_go_ahead_while_under_a_quarter_of_the_sessions_hold_one() {
    assert_eq!(shares::urgent_ahead(0, 0), 1);
    assert_eq!(shares::urgent_ahead(0, 3), 1);
    assert_eq!(shares::urgent_ahead(1, 3), 0);
    assert_eq!(shares::urgent_ahead(1, 4), 0);
    assert_eq!(shares::urgent_ahead(1, 5), 1);
    assert_eq!(shares::urgent_ahead(9, 40), 1);
    assert_eq!(shares::urgent_ahead(10, 40), 0);
    assert_eq!(shares::urgent_ahead(14, 40), 0);
}
