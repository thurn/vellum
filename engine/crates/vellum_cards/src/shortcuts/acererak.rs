//! Acererak the Archlich cast again and again for free, with Aluren or Omniscience on the
//! battlefield: each cast returns Acererak to its owner's hand and ventures into the dungeon.
//! Lost Mine of Phandelver's Dark Pool drains each opponent for 1, and its Temple of Dumathoin
//! draws a card as the dungeon is completed, so the loop wins once the opponents' life runs out
//! and loses if the library runs out first.

use super::prelude::*;

pub static SHORTCUT: ShortcutDef = ShortcutDef {
    card: Card::AcererakTheArchlich,
    summary: "Cast Acererak for free: it returns to your hand and you venture into Lost Mine of Phandelver, whose Dark Pool drains each opponent for 1. The loop repeats until they lose.",
    pieces: &[(Card::AcererakTheArchlich, Zone::Hand)],
    needs_one: &[
        (Card::Aluren, Zone::Battlefield),
        (Card::Omniscience, Zone::Battlefield),
    ],
    iteration: &[
        ShortcutStep::Cast {
            card: Card::AcererakTheArchlich,
            costs: Castings::FREE,
        },
        // Acererak, then its enter trigger, then the room's ability.
        ShortcutStep::Pass,
        ShortcutStep::Pass,
        ShortcutStep::Pass,
    ],
    answers: &[
        ShortcutAnswer {
            purpose: Purpose::Dungeon,
            pick: ShortcutPick::Named(Card::LostMineOfPhandelver),
        },
        ShortcutAnswer {
            purpose: Purpose::Room,
            pick: ShortcutPick::Named("Mine Tunnels"),
        },
        ShortcutAnswer {
            purpose: Purpose::Room,
            pick: ShortcutPick::Named("Dark Pool"),
        },
        ShortcutAnswer {
            purpose: Purpose::Scry,
            pick: ShortcutPick::Default,
        },
    ],
    options: &[],
    outcome: ShortcutOutcome::Win,
};
