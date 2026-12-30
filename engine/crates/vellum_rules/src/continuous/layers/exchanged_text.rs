//! The permanents whose text boxes an effect exchanged ([`State::exchanged_text`]), as layer 3
//! leaves them (see [CR 613.1c]): "Layer 3: Text-changing effects are applied." Each has lost the
//! abilities of its own face and has those of the text it took, listed as those of the cards under a
//! merged permanent are ([`merged`]). A static ability it took has the timestamp of the permanent
//! that has it now (see [CR 613.7a]).
//!
//! Implements: none. Applies the exchanged texts that the Effects store holds.
//!
//! [CR 613.1c]: https://yawgatog.com/resources/magic-rules/#R6131c
//! [CR 613.7a]: https://yawgatog.com/resources/magic-rules/#R6137a
//! [`State::exchanged_text`]: crate::state::State::exchanged_text

use vellum_kernel::derive::Rederive;

use crate::card::{AbilityIx, BasicLandTypes, Keywords, Types};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{AbilityMask as _, Flag};
use crate::table::GameTable;

use super::{Applying, copied, merged};

/// Takes from each permanent with exchanged text the abilities and keywords of its own face, and
/// lists the static abilities of the text it has instead. Returns whether there is such a
/// permanent, and [`Full`] if the mask of lost abilities or the list had no room.
///
/// The effects of its own static abilities may be listed already. None of them begins, since the
/// permanent no longer has the ability as its layer comes up ([`super::members`]). Those of its
/// other text, of a permanent that is a copy, were listed with its copiable values.
///
/// Out of line: only a game with a text change and a card that exchanges text comes here.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
pub(super) fn list<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    list: &mut Option<Applying<L>>,
) -> (bool, Result<(), Full>) {
    let mut any = false;
    let mut listed = Ok(());
    for at in 0..s.battlefield().len() {
        let slot = s.battlefield()[at];
        let Some(text) = s.exchanged_text(slot) else {
            continue;
        };
        any = true;
        let face = s.definition(slot).face(t);
        let types = face.subtypes.read(&s.type_line_words(slot));
        let row = &mut s.results()[at];
        for (_, n) in face.abilities.iter().zip(0..) {
            match row.lost.with(AbilityIx::new(n)) {
                Some(without) => row.lost = without,
                None => listed = Err(Full::here()),
            }
        }
        row.keywords = text.keywords(t);
        if face.types.intersects(Types::LAND) {
            // The mana ability of a basic land type is no part of the text (see CR 305.6).
            row.keywords = (row.keywords).union(BasicLandTypes::of(types).mana());
        }
        if !s.object(slot).flags().has(Flag::Copy) {
            listed = listed.and(copied::copy_grants(s, t, at));
            listed = listed.and(merged::list(s, t, list, at).1);
        }
    }
    (any, listed)
}

/// Has each permanent with exchanged text be every creature type if that text has changeling, and
/// only those of its type line if its own text had it and went (see [CR 702.73a]): "Changeling is a
/// characteristic-defining ability. “Changeling” means “This object is every creature type.”"
/// Called with the type lines read.
///
/// [CR 702.73a]: https://yawgatog.com/resources/magic-rules/#R70273a
#[cold]
#[inline(never)]
pub(super) fn define_types<L: Layout>(s: &mut Rederive<'_, L>, t: &GameTable) {
    for at in 0..s.battlefield().len() {
        let slot = s.battlefield()[at];
        let Some(text) = s.exchanged_text(slot) else {
            continue;
        };
        let own = s.copiable(slot).keywords(t).contains(Keywords::CHANGELING);
        let row = &mut s.results()[at];
        if own {
            row.subtypes = row.subtypes.without_printed_changeling(t.subtypes());
        }
        if text.keywords(t).contains(Keywords::CHANGELING)
            && row.types.intersects(Types::CREATURE.union(Types::KINDRED))
        {
            row.subtypes = row.subtypes.with_every_creature_type();
        }
    }
}
