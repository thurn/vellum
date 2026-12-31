//! Writes `Subtype` and the `counter_kinds!` list from Scryfall's catalogs, and the table of
//! stickers from the list of printed sheets.

fn main() {
    vellum_card_build::catalogs::vocabulary();
}
