use serde_json::Value;
use vellum_card::FaceIx;
use vellum_engine::CardTable;

use super::set_version;
use crate::SessionError;

/// Version 22 records an emblem by the name of the face that makes it. Earlier saves
/// could record it under the full name of a double-faced card, which has no art record.
pub(super) fn v21_to_v22(
    mut file: Value,
    cards: &'static CardTable,
) -> Result<Value, SessionError> {
    rename_emblems(&mut file, cards);
    set_version(&mut file, 22)?;
    Ok(file)
}

fn rename_emblems(value: &mut Value, cards: &CardTable) {
    match value {
        Value::Object(fields) => fields
            .values_mut()
            .for_each(|value| rename_emblems(value, cards)),
        Value::Array(items) => items
            .iter_mut()
            .for_each(|value| rename_emblems(value, cards)),
        Value::String(name) => {
            if let Some(new_name) = emblem_name(name, cards) {
                new_name.clone_into(name);
            }
        }
        _ => {}
    }
}

/// The old name identifies only the card. Rename it when exactly one of its tokens
/// is an emblem named for one of the card's faces.
fn emblem_name(name: &str, cards: &CardTable) -> Option<&'static str> {
    let card_name = name.strip_suffix(" Emblem")?;
    let (front, back) = card_name.split_once(" // ")?;
    let card = cards.get(front)?;
    if card.other_face_name(FaceIx::FRONT)? != back {
        return None;
    }
    let mut emblems = card.tokens.iter().filter_map(|token| {
        let face = token.name.strip_suffix(" Emblem")?;
        (face == front || face == back).then_some(token.name)
    });
    let emblem = emblems.next()?;
    emblems.next().is_none().then_some(emblem)
}
