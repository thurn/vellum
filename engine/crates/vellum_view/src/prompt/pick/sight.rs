//! Whether what a pick offers can be picked where it lies.

use vellum_engine::Layout;
use vellum_engine::card::Purpose;

use super::{ObjectId, Table, ZoneName, object};

/// Whether every object of `offered` lies where the player sees and can click it: on the
/// battlefield or the stack, or in their hand for a pick of a permanent or a card in hand.
pub(super) fn lie_in_sight<L: Layout>(
    table: &Table<'_, L>,
    purpose: Purpose,
    offered: &[ObjectId],
) -> bool {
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
