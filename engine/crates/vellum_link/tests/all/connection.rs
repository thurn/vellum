//! Connections carry the caller's messages, answer and send heartbeats, and close a link
//! whose peer stops answering.

use std::time::Duration;

use vellum_link::{
    Beat, Connection, Link, LinkError, PING_INTERVAL, Pings, memory,
    wire::{decode, encode},
};

use crate::wire::Message;

fn pings() -> Pings<Message> {
    Pings {
        ping: |n| Message::Ping { n },
        pong: |n| Message::Pong { n },
        read: |message| match *message {
            Message::Ping { n } => Some(Beat::Ping(n)),
            Message::Pong { n } => Some(Beat::Pong(n)),
            _ => None,
        },
    }
}

#[test]
fn a_connection_answers_pings_and_returns_other_messages() {
    let (link, mut peer) = memory::pair();
    let mut connection =
        Connection::new(link.with_peer_key([3; 32]), pings(), PING_INTERVAL).unwrap();
    peer.send(&encode(&Message::Ping { n: 9 })).unwrap();
    peer.send(&encode(&Message::Leave)).unwrap();
    assert_eq!(connection.receive(), Ok(Message::Leave));
    assert_eq!(decode(&peer.receive().unwrap()), Ok(Message::Pong { n: 9 }));
    assert_eq!(connection.peer().key, Some([3; 32]));

    connection
        .outbox()
        .send(&Message::Hello {
            name: "Mara".into(),
        })
        .unwrap();
    assert_eq!(
        decode(&peer.receive().unwrap()),
        Ok(Message::Hello {
            name: "Mara".into()
        })
    );
}

#[test]
fn a_connection_pings_and_measures_the_round_trip() {
    let (link, mut peer) = memory::pair();
    let mut connection = Connection::new(link, pings(), Duration::from_millis(10)).unwrap();
    let answerer = std::thread::spawn(move || {
        let Ok(Message::Ping { n }) = decode(&peer.receive().unwrap()) else {
            panic!("expected a ping");
        };
        peer.send(&encode(&Message::Pong { n })).unwrap();
        peer.send(&encode(&Message::Leave)).unwrap();
        peer
    });
    assert_eq!(connection.receive(), Ok(Message::Leave));
    assert!(connection.peer().round_trip.is_some());
    drop(answerer.join().unwrap());
}

#[test]
fn a_connection_closes_after_three_unanswered_pings() {
    let (link, mut peer) = memory::pair();
    let mut connection = Connection::new(link, pings(), Duration::ZERO).unwrap();
    assert_eq!(connection.receive(), Err(LinkError::Closed));
    for n in 0..3 {
        assert_eq!(decode(&peer.receive().unwrap()), Ok(Message::Ping { n }));
    }
    drop(connection);
    assert_eq!(peer.receive(), Err(LinkError::Closed));
}

#[test]
fn a_malformed_frame_is_refused_and_a_final_message_arrives_before_the_close() {
    let (link, mut peer) = memory::pair();
    let mut connection = Connection::new(link, pings(), PING_INTERVAL).unwrap();
    peer.send(b"not a frame").unwrap();
    assert!(matches!(connection.receive(), Err(LinkError::Refused(_))));
    connection.outbox().finish(&Message::Leave).unwrap();
    assert_eq!(decode(&peer.receive().unwrap()), Ok(Message::Leave));
    assert_eq!(peer.receive(), Err(LinkError::Closed));
}

#[test]
fn the_first_message_can_wait_without_heartbeats() {
    let (link, mut peer) = memory::pair();
    let connection = Connection::new(link, pings(), Duration::ZERO).unwrap();
    assert_eq!(connection.receive_timeout(Duration::ZERO), Ok(None));
    peer.send(&encode(&Message::Hello {
        name: "Mara".into(),
    }))
    .unwrap();
    assert_eq!(
        connection.receive_timeout(Duration::from_secs(5)),
        Ok(Some(Message::Hello {
            name: "Mara".into()
        }))
    );
}
