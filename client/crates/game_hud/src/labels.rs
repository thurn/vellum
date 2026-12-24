//! The game vocabulary used by frame probes.

use game_table::table::labels::{
    ABILITY_ROLE, COPY_NOTE, FACE_NOTE, LEFT_LOCKED, LOADING, OVERLAPPED, PHASED_OUT, PICKED,
    RIGHT_LOCKED, TAPPED,
};
use kit_frame::frame::Labels;

pub const GAME_LABELS: Labels = {
    let mut labels = Labels::DEFAULT
        .with_state(TAPPED, "tapped")
        .with_state(PHASED_OUT, "phased-out")
        .with_state(PICKED, "picked")
        .with_state(OVERLAPPED, "overlapped")
        .with_state(LOADING, "loading");
    labels.count = Some("pile");
    labels.annotations[COPY_NOTE] = Some("copy");
    labels.annotations[FACE_NOTE] = Some("note");
    labels.annotations[LEFT_LOCKED] = Some("locked");
    labels.annotations[RIGHT_LOCKED] = Some("locked");
    labels.roles = &[ABILITY_ROLE];
    labels
};
