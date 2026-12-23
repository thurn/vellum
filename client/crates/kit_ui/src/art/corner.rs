//! The corner badges that say how a card was, or can be, cast (`table::badges`).

use kit_base::atlas::artwork::Artwork;

use super::icons::{filled, mark, stroked};
use crate::widgets::icons::{AIRBEND, GIFT, MAYHEM, WEB};

/// The badges, in ID order.
pub(super) const ALL: [Artwork; 4] = [
    // A spider's web, the corner badge of a spell cast for its web-slinging cost
    // (`table::badges`): four crossed threads under two rings that sag between them.
    mark(
        WEB,
        &[
            stroked(
                "M14.84 10.83 L1.16 5.17 M10.83 14.84 L5.17 1.16 M5.17 14.84 L10.83 1.16 M1.16 10.83 L14.84 5.17",
                0.9,
            ),
            stroked(
                "M13.73 10.37 Q10.72 10.72 10.37 13.73 Q8 11.84 5.63 13.73 Q5.28 10.72 2.27 10.37 Q4.16 8 2.27 5.63 Q5.28 5.28 5.63 2.27 Q8 4.16 10.37 2.27 Q10.72 5.28 13.73 5.63 Q11.84 8 13.73 10.37 M11.14 9.3 Q9.49 9.49 9.3 11.14 Q8 10.11 6.7 11.14 Q6.51 9.49 4.86 9.3 Q5.89 8 4.86 6.7 Q6.51 6.51 6.7 4.86 Q8 5.89 9.3 4.86 Q9.49 6.51 11.14 6.7 Q10.11 8 11.14 9.3",
                0.9,
            ),
        ],
    ),
    // Two curling lines of wind, the corner badge of an airbent card (`table::badges`).
    mark(
        AIRBEND,
        &[stroked(
            "M1.2 7 H10.6 A2.9 2.9 0 1 0 7.7 4.1 A1.35 1.35 0 0 0 10.2 4.8 M3.4 10 H12.2 A2.3 2.3 0 1 1 9.9 12.3 A1.05 1.05 0 0 1 11.8 11.8",
            1.6,
        )],
    ),
    // A jagged crown over its band, the corner badge of a card cast, or castable, for its mayhem
    // cost (`table::badges`). It stands for the crown MTG Arena puts there (`VXnx3DA7NkQ` 13:54.0).
    mark(
        MAYHEM,
        &[filled(
            "M2.6 11 L0.8 4.2 L4.4 6.6 L5.4 1.4 L8 5.4 L10.6 1.4 L11.6 6.6 L15.2 4.2 L13.4 11 Z M3 12.4 H13 L12.6 14.6 H3.4 Z",
        )],
    ),
    // A parcel with a bow, the corner badge of a spell whose gift was promised
    // (`table::badges`).
    mark(
        GIFT,
        &[
            filled(
                "M1 5.2 H7.2 V8.2 H1 Z M8.8 5.2 H15 V8.2 H8.8 Z M2 9.2 H7.2 V15 H2 Z M8.8 9.2 H14 V15 H8.8 Z",
            ),
            stroked(
                "M8 4.6 C6.6 0.8 2.6 0.8 3.4 3 C3.9 4.3 6.4 4.6 8 4.6 C9.6 4.6 12.1 4.3 12.6 3 C13.4 0.8 9.4 0.8 8 4.6",
                1.4,
            ),
        ],
    ),
];
