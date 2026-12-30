//! The names first printed in an expansion, for `vellum_card`'s `SetCode`: a set crate's
//! `FirstPrinted` type, with a constant for each code its card files name.

use std::collections::{BTreeMap, BTreeSet};

use crate::store::Store;

/// The printed name of each expansion a card file may name. The card store has only codes, so a
/// card that names another expansion adds its name here.
const SET_NAMES: [(&str, &str); 3] = [
    ("arn", "Arabian Nights"),
    ("atq", "Antiquities"),
    ("hml", "Homelands"),
];

/// The `(camel, value)` of each constant of `FirstPrinted`, for the codes spelled `used`, each
/// `FirstPrinted::<used>` of the crate's files.
pub(crate) fn constants(
    store: &Store,
    used: &BTreeSet<String>,
) -> Result<Vec<(String, String)>, String> {
    let printed: BTreeMap<&str, &str> = SET_NAMES.into_iter().collect();
    let mut constants = Vec::new();
    for camel in used {
        let code = camel.to_ascii_lowercase();
        let name = printed.get(code.as_str()).ok_or_else(|| {
            format!(
                "FirstPrinted::{camel}: add the name of {code:?} to vellum_card_build's SET_NAMES"
            )
        })?;
        let sets = [code.clone()];
        let mut names = BTreeSet::new();
        for card in store.first_printed_in(&sets) {
            names.extend(store.card(card)?.faces.into_iter().map(|face| face.name));
        }
        if names.is_empty() {
            return Err(format!(
                "FirstPrinted::{camel}: the card store has no card first printed in {code:?}"
            ));
        }
        let names: Vec<String> = names.into_iter().collect();
        constants.push((
            camel.clone(),
            format!(
                "&vellum_card::definition::SetCode {{ code: {code:?}, name: {name:?}, names: \
                 &{names:?} }}"
            ),
        ));
    }
    Ok(constants)
}
