use super::{Flag, ObjectFlags};
use crate::ids::Seat;

#[test]
fn attached_player_round_trips_every_seat_without_clobbering_other_flags() {
    let mut flags = ObjectFlags::NONE;
    flags.set(Flag::Token, true);
    flags.set(Flag::Flipped, true);
    flags.set(Flag::MergedTokenStatusDiffers, true);
    flags.set_deathtouch(true);

    for seat in Seat::ALL {
        flags.set_attached_player(Some(seat));
        assert_eq!(flags.attached_player(), Some(seat));
        assert!(flags.has(Flag::Token));
        assert!(flags.has(Flag::Flipped));
        assert!(flags.has(Flag::MergedTokenStatusDiffers));
        assert!(flags.deathtouch());
    }

    flags.set_attached_player(None);
    assert_eq!(flags.attached_player(), None);
    assert!(flags.has(Flag::Token));
    assert!(flags.has(Flag::Flipped));
    assert!(flags.deathtouch());

    flags.set_attached_player(Some(Seat::P3));
    let kept = flags.kept_across_zones();
    assert_eq!(kept.attached_player(), None);
    assert!(kept.has(Flag::Token));
    assert!(!kept.has(Flag::Flipped));
    assert!(!kept.has(Flag::MergedTokenStatusDiffers));
    assert!(!kept.deathtouch());
}
