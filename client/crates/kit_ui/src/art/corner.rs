//! The corner badges that say how a card was, or can be, cast (`table::badges`).

use kit_base::atlas::artwork::Artwork;

use super::icons::{filled, mark, pierced, stroked};
use crate::widgets::icons::{
    AIRBEND, ESCAPE, GIFT, IMPROVISE, LAMP, MAYHEM, OMEN, PARTY, PLOT, REVOLT, SPECTACLE,
    SUSPECTED, WEB,
};

/// The badges, in ID order, but for [`PLOTTED`], [`LAMP_LIT`], [`SUSPECT`], [`ESCAPED`] and
/// [`HALVED_MASK`].
pub(super) const ALL: [Artwork; 5] = [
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
    // A Dragon's head in profile, its jaws open and two horns and a crest swept back over its
    // neck, the corner badge of a spell cast as an Omen (`table::badges`). It stands for the
    // Dragon that MTG Arena puts there (`SsXhLYvN2gk` 43:22.0).
    mark(
        OMEN,
        &[pierced(
            "M0.6 8.4 L1.4 6.4 L3.4 6.2 L6.2 4.2 C8.4 3.6 11.4 3 14.4 0.6 C13.8 3 12.4 4.6 10.6 5.4 C12.6 5.6 14.2 5.4 15.6 4.6 C15 6.6 13.6 7.8 12 8.2 L15.2 9.4 L12.8 10.6 L15.4 13 L13.4 13.2 L14.4 15.6 H6.8 C8.2 14.4 8.6 13 8 11.6 L6 11.8 L2.4 13.4 L1.6 12 L5.4 9.8 L3.6 9 L2.8 10.2 L2 9 L1 9.8 Z M5.8 6.2 L8 6 L7 7.4 Z",
        )],
    ),
];

/// The wheel of a spur, eight points round a hole, the corner badge of a plotted card
/// (`table::badges`). It stands for the sunburst that MTG Arena puts there
/// (`KjeB9GiU-3c` 1:04:54.0).
///
/// Its ID follows those of the chevrons of a player's speed, so its artwork does too
/// ([`super::speed::ALL`]).
pub(super) const PLOTTED: Artwork = mark(
    PLOT,
    &[pierced(
        "M8.00 0.60 L9.53 4.30 L13.23 2.77 L11.70 6.47 L15.40 8.00 L11.70 9.53 L13.23 13.23 L9.53 11.70 L8.00 15.40 L6.47 11.70 L2.77 13.23 L4.30 9.53 L0.60 8.00 L4.30 6.47 L2.77 2.77 L6.47 4.30 Z M8 5.9 A2.1 2.1 0 1 0 8 10.1 A2.1 2.1 0 1 0 8 5.9 Z",
    )],
);

/// A light bulb over its screw, the tile that says whether a Case is solved (`table::badges`). MTG
/// Arena puts a lamp there once the Case is (`VBLoMG5n7uQ` 21:15).
///
/// Its ID follows the keyhole's, so its artwork does too (`TABLE_MARKS` in [`super::icons`]).
pub(super) const LAMP_LIT: Artwork = mark(
    LAMP,
    &[
        filled(
            "M8 0.7 A5.2 5.2 0 0 0 4.9 10.1 C5.5 10.6 5.8 11.1 5.8 11.7 H10.2 C10.2 11.1 10.5 10.6 11.1 10.1 A5.2 5.2 0 0 0 8 0.7 Z",
        ),
        filled("M5.8 12.5 H10.2 V13.7 H5.8 Z M6.6 14.4 H9.4 V15.5 H6.6 Z"),
    ],
);

/// A creased hat over a face with two eyes, its collar turned up, the suspected tile
/// (`table::badges`). It stands for the hatted face that MTG Arena puts there
/// (`vYdcbVfqAvQ` 43:18).
///
/// Its ID follows the lamp's, so its artwork does too (`TABLE_MARKS` in [`super::icons`]).
pub(super) const SUSPECT: Artwork = mark(
    SUSPECTED,
    &[
        filled("M4.4 4.6 L5.2 1.2 Q6.6 0.6 8 1.6 Q9.4 0.6 10.8 1.2 L11.6 4.6 Z"),
        filled("M0.8 5.4 H15.2 V7 H0.8 Z"),
        pierced(
            "M4 7.8 H12 V9.4 Q12 12.6 8 13.4 Q4 12.6 4 9.4 Z M5.2 8.8 V10 H7.2 V8.8 Z M8.8 8.8 V10 H10.8 V8.8 Z",
        ),
        filled("M1.8 15.4 L3 11.6 L7.4 15.4 Z M14.2 15.4 L13 11.6 L8.6 15.4 Z"),
    ],
);

/// Two links of a chain, parted, with sparks where it snapped: the corner badge of a card with
/// escape (`table::badges`). It stands for the broken chain that MTG Arena puts there
/// (`G-0349Izc0U` 5:02.0).
///
/// Its ID follows the suspected face's, so its artwork does too (`TABLE_MARKS` in
/// [`super::icons`]).
pub(super) const ESCAPED: Artwork = mark(
    ESCAPE,
    &[
        stroked(
            "M4.38 1.56 L6.64 3.82 A2 2 0 0 1 3.82 6.64 L1.56 4.38 A2 2 0 0 1 4.38 1.56 Z M12.18 9.36 L14.44 11.62 A2 2 0 0 1 11.62 14.44 L9.36 12.18 A2 2 0 0 1 12.18 9.36 Z",
            1.7,
        ),
        stroked(
            "M9 5.4 L9.6 3.2 M10.6 7 L12.8 6.4 M7 10.6 L6.4 12.8 M5.4 9 L3.2 9.6",
            1.2,
        ),
    ],
);

/// A horned mask split down the middle, a slanted eye in each half, the corner badge of a spell
/// cast for its spectacle cost (`table::badges`). It stands for the split mask that MTG Arena puts
/// there (`AhTcvQ-lQQQ` 11:55.0, `LnC4VDdzG6E` 24:55.8).
///
/// Its ID follows the broken chain's, so its artwork does too (`TABLE_MARKS` in
/// [`super::icons`]).
pub(super) const HALVED_MASK: Artwork = mark(
    SPECTACLE,
    &[pierced(
        "M7.3 4.9 L5.7 4.3 L4.7 0.7 L3.4 3.5 L1.3 1.5 L2 5.2 L0.6 6.1 L2.4 9.6 L4.7 12.4 L5.3 15.2 L7.3 13.7 Z M3.1 7 L6.4 8.4 L4.5 9.4 Z M8.7 4.9 L10.3 4.3 L11.3 0.7 L12.6 3.5 L14.7 1.5 L14 5.2 L15.4 6.1 L13.6 9.6 L11.3 12.4 L10.7 15.2 L8.7 13.7 Z M12.9 7 L9.6 8.4 L11.5 9.4 Z",
    )],
);

/// A wrench in a gear, the corner badge of a spell with improvise (`table::badges`), as MTG
/// Arena puts there (`Q-Hlet3WXig` 33:50.0, `AhTcvQ-lQQQ` 20:07.0).
///
/// Its ID follows the split mask's, so its artwork does too (`TABLE_MARKS` in [`super::icons`]).
pub(super) const GEARED_WRENCH: Artwork = mark(
    IMPROVISE,
    &[
        stroked("M8 2.4 A5.6 5.6 0 0 1 8 13.6 A5.6 5.6 0 0 1 8 2.4 Z", 1.3),
        stroked(
            "M12.99 10.07 L14.56 10.72 M10.07 12.99 L10.72 14.56 M5.93 12.99 L5.28 14.56 M3.01 10.07 L1.44 10.72 M3.01 5.93 L1.44 5.28 M5.93 3.01 L5.28 1.44 M10.07 3.01 L10.72 1.44 M12.99 5.93 L14.56 5.28",
            1.9,
        ),
        stroked("M5.6 10.4 L8.4 7.6", 1.9),
        stroked("M8.9 5.2 A2 2 0 1 0 10.8 7.1", 1.5),
    ],
);

/// A disc under a pointed arch, the corner badge of a spell with a revolt ability
/// (`table::badges`), as MTG Arena puts there whether or not a permanent has left
/// (`5UHzpVvUkfI` 48:42.0, 53:26.5).
///
/// Its ID follows the wrench's, so its artwork does too (`TABLE_MARKS` in [`super::icons`]).
pub(super) const ARCH: Artwork = mark(
    REVOLT,
    &[
        pierced(
            "M8 0.6 C12 0.6 14 4.5 14 8 C14 12.6 11.2 15.4 8 15.4 C4.8 15.4 2 12.6 2 8 C2 4.5 4 0.6 8 0.6 Z M8 2.2 C8.6 6 10.4 9 12.9 11.2 C12 13.4 10.2 14.5 8 14.5 C5.8 14.5 4 13.4 3.1 11.2 C5.6 9 7.4 6 8 2.2 Z",
        ),
        filled("M8 9.2 A2.4 2.4 0 0 1 8 14 A2.4 2.4 0 0 1 8 9.2 Z"),
    ],
);

/// Four diamonds set in a diamond, one for each place in a party: the badge of a card that
/// counts one (`table::badges`). It stands for the four-diamond icon that MTG Arena puts
/// there (`5kkWu5BExSs` 24:10.5).
///
/// Its ID follows the arch's, so its artwork does too (`TABLE_MARKS` in [`super::icons`]).
pub(super) const FOUR_DIAMONDS: Artwork = mark(
    PARTY,
    &[filled(
        "M8 0.8 L11.2 4 L8 7.2 L4.8 4 Z M12 4.8 L15.2 8 L12 11.2 L8.8 8 Z M8 8.8 L11.2 12 L8 15.2 L4.8 12 Z M4 4.8 L7.2 8 L4 11.2 L0.8 8 Z",
    )],
);
