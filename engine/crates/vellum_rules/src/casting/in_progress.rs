//! Whether a player is in the middle of casting a spell with some keyword, for "when you sacrifice
//! this creature while casting a spell with emerge".
//!
//! Implements: none. Answers a question the triggers of a sacrifice ask of a cast.

use crate::card::{CastingOption, ReducingKeyword};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{CastKind, Pending, StackItem, State};
use crate::table::GameTable;

use super::legal::granted::given_emerge;
use super::steps::top;

/// Whether `player` is casting a spell with `keyword`: from the spell's move to the stack until
/// it becomes cast (see CR 601.2a and see CR 601.2i), so a permanent sacrificed for the spell's
/// cost or for a mana ability activated to pay it counts, and one sacrificed for mana before the
/// spell was announced, or in response to it, does not. The spell has the keyword whatever cost it
/// is cast for: Foul Emissary's ruling says "whether or not you're casting that spell for its
/// emerge cost". It has it if its face prints it or an effect gives it.
///
/// The pending casting says that the cast is under way, which every cast in a game with
/// [`crate::table::Capability::WatchesCastSacrifices`] keeps, even one that asks its caster
/// nothing.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(crate) fn is_casting_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    keyword: ReducingKeyword,
) -> bool {
    let casts = matches!(s.pending(), Pending::Casting(c)
        if c.player == player && matches!(c.kind, CastKind::Spell(_)));
    if !casts {
        return false;
    }
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = top(s).item
    else {
        return false;
    };
    let face = t.def(card).face(face);
    let printed = (face.casting.iter())
        .any(|option| matches!(option, CastingOption::Reduced { keyword: k, .. } if *k == keyword));
    // The effect that gave the keyword may have left by now, sacrificed for the same spell, so
    // what the spell is cast for says it too.
    printed
        || match keyword {
            ReducingKeyword::Emerge => {
                costs.has_granted_emerge() || given_emerge(s, t, player, object.slot, face)
            }
            ReducingKeyword::Harmonize => costs.has_granted_harmonize(),
            // No effect gives a spell offering.
            ReducingKeyword::Offering => false,
        }
}
