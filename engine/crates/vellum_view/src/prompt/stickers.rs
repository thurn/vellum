//! Which sticker goes on an object ([`Purpose::ChooseSticker`](vellum_engine::card::Purpose::ChooseSticker)).

use vellum_card::{Purpose, SheetId, StickerId};
use vellum_engine::{Choice, Decision, GameTable, Layout, Observation, Opt};
use vellum_messages::Msg;
use vellum_protocol::prompt::{ModeOption, ModeSelection, ShapeBody, StickerOption};

use super::PromptView;

/// The chooser of a sticker: every sticker of the kind asked for on the player's sheets, in printed
/// order. One that is on an object already, or that costs more than they may choose, stays in its
/// place without an answer, and the line under the question says how many tickets they have. The end
/// is a button under them, and so is the way back to the choice of the object, if they made one.
pub(super) fn show<L: Layout>(
    view: &mut PromptView,
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) {
    let Some(asked) = d.prompt.sticker_asked() else {
        return;
    };
    let unused = obs.shown().unused_stickers(d.player);
    let slots = obs.shown().sheets(d.player).flat_map(|(place, sheet)| {
        (0..SheetId::SLOTS).map(move |slot| (sheet, StickerId { sheet: place, slot }))
    });
    let mut costs = false;
    let options: Vec<ModeOption> = slots
        .filter_map(|(sheet, id)| {
            let sticker = sheet.sticker(id.slot);
            if asked.kind.is_some_and(|kind| sticker.face.kind() != kind) {
                return None;
            }
            let number = u64::from(Purpose::sticker_option(id));
            let option = Opt::Number(vellum_engine::Number::try_from_u64(number)?);
            let candidate = (0..d.len())
                .find(|&i| d.candidates.option(Choice::at(i)) == Some(option))
                .and_then(|i| u16::try_from(i).ok());
            let used = !unused.iter().any(|&(other, _)| other == id);
            // An ability that the game has no rules text for is offered at no price.
            if candidate.is_none() && !used && u16::from(sticker.tickets) <= asked.cap {
                return None;
            }
            costs |= sticker.tickets > 0;
            Some(ModeOption {
                label: crate::protocol::choice_label(t, obs, d, option)?,
                candidate,
                additional_cost: None,
                name: None,
                pawprints: None,
                token_printing: None,
                player: None,
                face_down: false,
                sticker: Some(StickerOption {
                    place: id.sheet,
                    sheet: sheet.number(),
                    slot: id.slot,
                    used,
                }),
            })
        })
        .collect();
    if costs {
        let cap = i64::from(asked.cap);
        view.subtitle = if asked.free {
            Msg::prompt_sticker_cap_free(cap)
        } else {
            Msg::prompt_sticker_cap_tickets(cap)
        };
    }
    if asked.again {
        view.words.decline = Msg::prompt_sticker_back();
    }
    // The tickets are no number of picks, so the chooser makes no room for that many.
    view.count = None;
    view.body = ShapeBody::Mode {
        about: view.about.clone(),
        piles: Vec::new(),
        selection: Some(ModeSelection {
            remaining: 1,
            repeat: false,
            picked: vec![0; options.len()],
            options,
            spree: None,
            shared: None,
            range: false,
            optional: false,
            budget: None,
        }),
        displays: Vec::new(),
    };
}
