//! Links deliver whole frames in order, close in both directions and refuse oversized frames.

use std::thread;

use vellum_link::{Link, LinkError, MAX_FRAME_SIZE, MemoryLink, Route, memory};

fn exchange_frames(mut first: impl Link + 'static, mut second: impl Link, route: Route) {
    assert_eq!(first.peer().route, route);
    assert_eq!(second.peer().route, route);
    let sender = thread::spawn(move || {
        first.send(&[]).unwrap();
        for number in 0..1000_u32 {
            first.send(&number.to_be_bytes()).unwrap();
        }
        assert_eq!(first.receive().unwrap(), b"received");
    });
    assert!(second.receive().unwrap().is_empty());
    for number in 0..1000_u32 {
        assert_eq!(second.receive().unwrap(), number.to_be_bytes());
    }
    second.send(b"received").unwrap();
    sender.join().unwrap();
    assert_eq!(second.receive(), Err(LinkError::Closed));
}

#[test]
fn memory_delivers_frames_in_order_in_both_directions() {
    let (first, second) = memory::pair();
    exchange_frames(first, second, Route::Memory);
}

#[test]
fn a_memory_link_reports_the_peer_key_it_was_given() {
    let (first, second) = memory::pair();
    let first = first.with_peer_key([7; 32]);
    assert_eq!(first.peer().key, Some([7; 32]));
    assert_eq!(second.peer().key, None);
}

#[test]
fn sever_closes_memory_in_both_directions() {
    let (mut first, mut second) = memory::pair();
    let mut sender = first.try_clone_sender().unwrap();
    first.send(b"queued").unwrap();
    first.sever();
    assert_eq!(second.receive().unwrap(), b"queued");
    assert_eq!(second.receive(), Err(LinkError::Closed));
    assert_eq!(first.receive(), Err(LinkError::Closed));
    assert_eq!(sender.send(b"late"), Err(LinkError::Closed));
}

#[test]
fn memory_sender_can_send_while_receiving() {
    let (mut first, mut second) = memory::pair();
    let mut sender = first.try_clone_sender().unwrap();
    let receiver = thread::spawn(move || {
        // The peer waits for the handle's frame before sending anything.
        assert_eq!(first.receive().unwrap(), b"reply");
        first.send(b"after dropping the sender").unwrap();
        assert_eq!(first.receive(), Err(LinkError::Closed));
    });
    sender.send(b"request").unwrap();
    assert_eq!(second.receive().unwrap(), b"request");
    drop(sender);
    second.send(b"reply").unwrap();
    assert_eq!(second.receive().unwrap(), b"after dropping the sender");
    drop(second);
    receiver.join().unwrap();
}

#[test]
fn closing_a_memory_sender_disconnects_both_ends() {
    let (mut first, mut second): (MemoryLink, MemoryLink) = memory::pair();
    let sender = first.try_clone_sender().unwrap();
    let receiver = thread::spawn(move || {
        assert_eq!(first.receive(), Err(LinkError::Closed));
    });
    sender.close().unwrap();
    assert_eq!(second.receive(), Err(LinkError::Closed));
    receiver.join().unwrap();
}

#[test]
fn links_refuse_oversized_sends_before_writing() {
    let oversized = vec![0; MAX_FRAME_SIZE + 1];
    let (mut first, mut second) = memory::pair();
    assert!(matches!(first.send(&oversized), Err(LinkError::Refused(_))));
    first.send(b"valid").unwrap();
    assert_eq!(second.receive().unwrap(), b"valid");
}
