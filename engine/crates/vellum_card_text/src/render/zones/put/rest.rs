//! Where cards left over from a dig go.

use crate::effect::LibraryRest;
use crate::render::Ctx;

use super::dig_rest_place;

/// Where the one card left over from a dig goes: as [`dig_rest_place`], without an order for
/// the bottom of the library.
pub(in crate::render::zones) fn other_place(rest: LibraryRest, library: &str) -> String {
    match rest {
        LibraryRest::Bottom(_) => format!("on the bottom of {library} library"),
        LibraryRest::Top => format!("on top of {library} library"),
        LibraryRest::Graveyard
        | LibraryRest::Exile
        | LibraryRest::Hand
        | LibraryRest::Shuffled
        | LibraryRest::TopOrBottom => dig_rest_place(rest, library),
    }
}

/// The cards left over from a dig and where they go, after "and": "the rest on the bottom
/// of your library in a random order", or "exile the rest".
pub(in crate::render::zones) fn dig_rest(c: &Ctx, rest: LibraryRest, library: &str) -> String {
    if rest == LibraryRest::Exile {
        format!("{} the rest", c.verb("exile", "exiles"))
    } else {
        format!("the rest {}", dig_rest_place(rest, library))
    }
}
