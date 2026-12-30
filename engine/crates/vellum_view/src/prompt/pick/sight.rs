//! Whether what a pick offers can be picked where it lies.

use vellum_engine::Layout;
use vellum_engine::card::Purpose;

use super::{Candidate, DecisionView, ObjectId, Table, ZoneName, object};

/// Whether every object of `offered` lies where the player sees and can click it: on the
/// battlefield or the stack, or in their hand for a pick of a permanent or a card in hand.
pub(super) fn lie_in_sight<L: Layout>(
    table: &Table<'_, L>,
    purpose: Purpose,
    offered: &[ObjectId],
) -> bool {
    // One browser keeps attachments from all eligible zones together.
    if purpose == Purpose::ChooseAttachment {
        return false;
    }
    if super::materials::asked(table) {
        return super::materials::lie_in_sight(table, offered);
    }
    // A cost that chooses a creature or a warped card in exile is picked where both lie: a
    // warped card its owner may cast waits in their hand's fan. So is a card it reveals from hand.
    let fan = vellum_engine::objects_being_chosen(table.shown, table.t).is_some();
    offered.iter().all(|&slot| {
        object(&table.view.objects, slot).is_some_and(|o| match o.zone {
            ZoneName::Battlefield | ZoneName::Stack => true,
            // Arena picks what to behold where it lies (`g_Oit-lEcs4` 12:08.0, 20:49.0).
            ZoneName::Hand => {
                fan || matches!(purpose, Purpose::SacrificeOrDiscard | Purpose::Behold)
            }
            ZoneName::Exile => fan && (o.castable_from_exile || o.castable_from_exile_later),
            _ => false,
        })
    })
}

/// Whether `decision` offers cards in graveyards and nothing else, while its prompt lies elsewhere,
/// with the card that asks. The pile of a graveyard shows only its top card, so the player could
/// not reach the others there.
pub(super) fn buried_in_graveyards<L: Layout>(
    table: &Table<'_, L>,
    decision: &DecisionView,
) -> bool {
    let from = decision.prompt.from.map(|lies| lies.zone);
    let mut offered = (decision.candidates.iter())
        .filter_map(|candidate| match candidate.option {
            Candidate::Object { slot } => Some(slot),
            _ => None,
        })
        .peekable();
    from != Some(ZoneName::Graveyard)
        && offered.peek().is_some()
        && offered.all(|slot| {
            object(&table.view.objects, slot).is_some_and(|o| o.zone == ZoneName::Graveyard)
        })
}
