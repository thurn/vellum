//! The changes that the ability putting a permanent onto the battlefield has it enter with.
//!
//! Implements: none. The changes are continuous effects that start with the arrival (see CR 614.12).

use crate::bitboard::Bitboard;
use crate::card::Words;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// What the ability that puts a permanent onto the battlefield has it enter changed to
/// ([`vellum_card::PutOnto`]'s `changed`), and the face that ability is on. An ability granted
/// this way is one that face lists, not one of the arriving card's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntryChange<L: Layout> {
    pub modifications: &'static [vellum_card::Modification],
    pub card: L::Card,
    pub face: vellum_card::FaceIx,
}

/// Starts what `change` says on the permanent that just arrived ("it's a Skeleton in
/// addition to its other types and has no abilities"), a continuous effect that lasts for as
/// long as it stays on the battlefield. It begins with the arrival, before anything reads the
/// permanent, so the permanent is never there without it (see CR 614.12). "It's a Treasure
/// artifact" sets the card type and the subtype, each in place of the old ones
/// (see [CR 205.1a](https://yawgatog.com/resources/magic-rules/#R2051a)): "the new subtype(s)
/// replaces any existing subtypes from the appropriate set".
#[cold]
#[inline(never)]
pub(crate) fn changed_as_entered<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: vellum_kernel::reference::Permanent<L>,
    change: EntryChange<L>,
) -> Result<(), Full> {
    use vellum_card::Modification;
    use vellum_kernel::effects::{LayerChange, Resolved};
    let EntryChange {
        modifications,
        card,
        face,
    } = change;
    let slot = permanent.slot();
    let Some(you) = s.object(slot).owner() else {
        return Ok(());
    };
    for &modification in modifications {
        let change = if let Modification::Grant(index) = modification {
            let grant = crate::state::GrantRef::<L>::on_face(t, card, face, index);
            LayerChange::Grant(grant.grant, Words::NONE)
        } else {
            // The definition check holds the others to modifications that read nothing.
            let chosen = |_| unreachable!("an entry change with a chosen modification");
            let resolved = LayerChange::resolve(modification, t, you, &Words::NONE, &chosen)?;
            let Resolved::Apply(change) = resolved else {
                unreachable!("an entry change that resolves to no layer change")
            };
            change
        };
        let one = s.permanents_in(Bitboard::single(slot));
        s.start_effect_on_set(
            card,
            one,
            &[change],
            vellum_kernel::store::Duration::Indefinite,
        )?;
    }
    Ok(())
}
