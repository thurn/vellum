//! What a listed face prints, in the asset workers' terms.

use game_table::faces::{PrintedText, SplitFace as ListedSplit, SplitPrint as ListedPrint};
use vellum_assets::{FaceText, SplitFace, SplitHalf, SplitPrint};
use vellum_protocol::protocol::DoorSide;

pub(crate) fn split_face(split: &ListedSplit) -> SplitFace {
    let printed = |print: ListedPrint| match print {
        ListedPrint::Sideways => SplitPrint::Sideways,
        ListedPrint::Aftermath => SplitPrint::Aftermath,
    };
    match split {
        ListedSplit::Whole(print, halves) => SplitFace::Whole(
            printed(*print),
            Box::new(halves.each_ref().map(|half| SplitHalf {
                name: half.name.clone(),
                colors: half.colors.clone(),
                text: face_text(&half.text),
            })),
        ),
        ListedSplit::Half(print, side) => SplitFace::Half {
            print: printed(*print),
            right: *side == DoorSide::Right,
        },
    }
}

pub(crate) fn face_text(text: &PrintedText) -> FaceText {
    FaceText {
        mana_cost: text.mana_cost.clone(),
        type_line: text.type_line.clone(),
        rules: text.rules.clone(),
        power: text.power.clone(),
        toughness: text.toughness.clone(),
        loyalty: text.loyalty.clone(),
        token: text.token,
    }
}
