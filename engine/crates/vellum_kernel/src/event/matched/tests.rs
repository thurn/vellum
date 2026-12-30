use vellum_card::{Castings, CounterKind, Zone};

use super::*;
use crate::event::CounterAction;
use crate::ids::{Seat, Slot};
use crate::layout::Small;
use crate::object::ObjectRef;

fn zone_change(from: Zone, to: Zone, reason: Reason) -> Event<Small> {
    Event::ZoneChange {
        object: ObjectRef {
            slot: Slot::new(0),
            incarnation: 1,
        },
        from,
        to,
        reason,
        library_top: None,
        multiplicity: (),
    }
}

#[test]
fn zone_change_classification_separates_enters_discard_and_graveyard() {
    let enters = zone_change(Zone::Stack, Zone::Battlefield, Reason::Effect);
    assert_eq!(enters.kind(), Some(EventKind::Enters));
    assert!(matches!(
        enters.matched(),
        Some(MatchedEvent::Enters { .. })
    ));
    assert!(enters.as_put_into_graveyard().is_none());

    let discard_to_gy = zone_change(Zone::Hand, Zone::Graveyard, Reason::Discard);
    assert_eq!(discard_to_gy.kind(), Some(EventKind::Discard));
    assert!(matches!(
        discard_to_gy.matched(),
        Some(MatchedEvent::Discard { .. })
    ));
    assert!(matches!(
        discard_to_gy.as_put_into_graveyard(),
        Some(MatchedEvent::PutIntoGraveyard {
            from: Zone::Hand,
            ..
        })
    ));

    let discard_to_exile = zone_change(Zone::Hand, Zone::Exile, Reason::Discard);
    assert_eq!(discard_to_exile.kind(), Some(EventKind::Discard));
    assert!(discard_to_exile.as_put_into_graveyard().is_none());

    let milled = zone_change(Zone::Library, Zone::Graveyard, Reason::Mill);
    assert_eq!(milled.kind(), Some(EventKind::PutIntoGraveyard));
    assert!(matches!(
        milled.matched(),
        Some(MatchedEvent::PutIntoGraveyard {
            from: Zone::Library,
            ..
        })
    ));

    let exiled = zone_change(Zone::Hand, Zone::Exile, Reason::Effect);
    assert_eq!(exiled.kind(), None);
    assert!(exiled.matched().is_none());
    assert!(exiled.as_put_into_graveyard().is_none());
}

#[test]
fn new_trigger_events_classify_to_their_kinds() {
    let object = ObjectRef {
        slot: Slot::new(0),
        incarnation: 1,
    };
    let cycled = Event::<Small>::Cycled {
        player: Seat::P0,
        card: object,
        x: 2,
    };
    assert_eq!(cycled.kind(), Some(EventKind::Cycled));
    assert!(matches!(
        cycled.matched(),
        Some(MatchedEvent::Cycled { x: 2, .. })
    ));
    let crime = Event::<Small>::Crime { player: Seat::P1 };
    assert_eq!(crime.kind(), Some(EventKind::Crime));
    let copied = Event::<Small>::SpellCopied {
        copy: object,
        controller: Seat::P1,
    };
    assert_eq!(copied.kind(), Some(EventKind::SpellCopied));
    assert!(matches!(
        copied.matched(),
        Some(MatchedEvent::Copied { cast: false, .. })
    ));
    for event in [cycled, crime, copied] {
        assert!(event.matched_secondary().is_none());
        assert!(event.as_cast_or_copy().is_none());
    }
}

#[test]
fn secondary_events_classify_only_through_matched_secondary() {
    let object = ObjectRef {
        slot: Slot::new(0),
        incarnation: 1,
    };
    let events: [(Event<Small>, EventKind); 7] = [
        (Event::Tap { object, by: None }, EventKind::Tapped),
        (Event::Untap { object }, EventKind::Untapped),
        (
            Event::LifeGain {
                player: Seat::P0,
                amount: 3,
            },
            EventKind::LifeGained,
        ),
        (
            Event::LifeLoss {
                player: Seat::P1,
                amount: 2,
            },
            EventKind::LifeLost,
        ),
        (
            Event::CountersAdded {
                object,
                kind: CounterKind::PlusOne,
                amount: 2,
                action: CounterAction::Plain,
                by: None,
            },
            EventKind::CountersPut,
        ),
        (
            Event::DieRolled {
                leads: true,
                player: Seat::P0,
                sides: 20,
                result: 7,
                natural: 9,
                result_row: None,
                source: None,
            },
            EventKind::DieRolled,
        ),
        (
            Event::CoinFlip {
                player: Seat::P0,
                won: true,
                source: object,
            },
            EventKind::FlipWon,
        ),
    ];
    for (event, kind) in events {
        assert!(event.matched().is_none(), "{event:?}");
        assert_eq!(event.kind(), None, "{event:?}");
        let secondary = event.matched_secondary().expect("classified");
        assert_eq!(secondary.kind(), kind, "{event:?}");
        assert!(super::super::Listens::SECONDARY.hears(kind), "{kind:?}");
    }
    assert!(matches!(
        events[4].0.matched_secondary(),
        Some(MatchedEvent::CountersPut { count: 2, .. })
    ));
}

#[test]
fn a_cast_is_also_a_cast_or_copy() {
    let spell = ObjectRef {
        slot: Slot::new(3),
        incarnation: 1,
    };
    let cast = Event::<Small>::Cast {
        spell,
        controller: Seat::P1,
        from: Zone::Hand,
        targets: crate::fixed::Fixed::default(),
        x: 0,
        costs: Castings::default(),
        flashback: false,
        replicates: 0,
        assisted: 0,
    };
    assert_eq!(cast.kind(), Some(EventKind::Cast));
    assert!(matches!(
        cast.as_cast_or_copy(),
        Some(MatchedEvent::Copied {
            controller: Seat::P1,
            cast: true,
            ..
        })
    ));
}
