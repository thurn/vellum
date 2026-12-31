//! `vellum_card`'s table of every sticker, `STICKERS`: the ten slots of each of the 48 sheets, from
//! the `sheets` list of `data/supplements.json`, which `tools/src/vellum_tools/supplements.py`
//! writes. A sheet's name is its three name stickers in order. Its Oracle text has a line for each
//! of the others that costs tickets, the two abilities and then the two powers and toughnesses,
//! and says nothing of its three pictures.

use std::fmt::Write as _;
use std::path::Path;

/// The sheets with a name sticker of more than one word, by insert number with their three name
/// stickers. The name of any other sheet is three words.
const LONG_NAMES: [(u64, [&str; 3]); 1] = [(23, ["Ancestral", "Hot Dog", "Minotaur"])];

/// The symbol of one ticket ([CR 107.17](https://yawgatog.com/resources/magic-rules/#R10717)).
const TICKET: &str = "{TK}";

/// Reads `data/supplements.json` below `root` and writes the table's source.
///
/// # Errors
///
/// When the file can't be read, or a sheet has not three names, two abilities and two powers and
/// toughnesses.
pub fn read(root: &Path) -> Result<String, String> {
    let path = root.join("data/supplements.json");
    println!("cargo:rerun-if-changed=../../../data/supplements.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    source(&text)
}

/// The source of the table, from the text of the file.
///
/// # Errors
///
/// [`read`]'s, for a file that was read.
pub fn source(text: &str) -> Result<String, String> {
    let json: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("supplements.json: {e}"))?;
    let sheets = json
        .get("sheets")
        .and_then(serde_json::Value::as_array)
        .ok_or("supplements.json has no list sheets")?;
    let mut rows = String::new();
    let mut texts = String::new();
    for (index, sheet) in sheets.iter().enumerate() {
        let number = sheet.get("number").and_then(serde_json::Value::as_u64);
        if number != Some(index as u64 + 1) {
            return Err(format!(
                "supplements.json: sheet {} is out of place",
                index + 1
            ));
        }
        let row = slots(index as u64 + 1, sheet)
            .ok_or_else(|| format!("supplements.json: sheet {} is no sheet", index + 1))?;
        writeln!(rows, "    [{row}],").unwrap();
        let [first, second] = (abilities(sheet))
            .ok_or_else(|| format!("supplements.json: sheet {} has no abilities", index + 1))?;
        writeln!(texts, "    [{first:?}, {second:?}],").unwrap();
    }
    Ok(format!(
        "/// Every sheet's stickers by slot, at its insert number less one.\n\
         static STICKERS: [[StickerDef; SheetId::SLOTS as usize]; SheetId::COUNT as usize] = \
         [\n{rows}];\n\n\
         /// The rules text of every sheet's two ability stickers, without reminder text.\n\
         static STICKER_TEXTS: [[&str; 2]; SheetId::COUNT as usize] = [\n{texts}];\n"
    ))
}

/// One sheet's ten stickers: names, pictures, abilities, then powers and toughnesses.
fn slots(number: u64, sheet: &serde_json::Value) -> Option<String> {
    let name = sheet.get("name")?.as_str()?;
    let text = sheet.get("oracle_text")?.as_str()?;
    let names = match LONG_NAMES.iter().find(|(long, _)| *long == number) {
        Some((_, names)) if names.join(" ") == name => names.to_vec(),
        Some(_) => return None,
        None => name.split(' ').collect(),
    };
    if names.len() != 3 {
        return None;
    }
    let mut row = String::new();
    let mut slot = |tickets: usize, face: &str| {
        write!(
            row,
            "StickerDef {{ tickets: {tickets}, face: StickerFace::{face} }}, "
        )
        .unwrap();
    };
    for word in names {
        slot(0, &format!("Name({word:?})"));
    }
    for art in 0..3 {
        slot(0, &format!("Art({art})"));
    }
    let lines: Vec<(usize, &str)> = text
        .lines()
        .map(|line| {
            let (cost, printed) = line.split_once(" — ")?;
            let tickets = cost.matches(TICKET).count();
            (tickets > 0 && cost.len() == tickets * TICKET.len()).then_some((tickets, printed))
        })
        .collect::<Option<_>>()?;
    let [first, second, sizes @ ..] = lines.as_slice() else {
        return None;
    };
    for &(tickets, printed) in [first, second] {
        if size(printed).is_some() {
            return None;
        }
        slot(tickets, "Ability(&[])");
    }
    if sizes.len() != 2 {
        return None;
    }
    for &(tickets, printed) in sizes {
        let (power, toughness) = size(printed)?;
        slot(tickets, &format!("PowerToughness({power}, {toughness})"));
    }
    Some(row)
}

/// What one sheet's two ability stickers print, without the reminder text in parentheses.
fn abilities(sheet: &serde_json::Value) -> Option<[String; 2]> {
    let mut lines = sheet.get("oracle_text")?.as_str()?.lines().map(|line| {
        let (_, printed) = line.split_once(" — ")?;
        let end = printed.find(" (").unwrap_or(printed.len());
        Some(printed[..end].to_owned())
    });
    Some([lines.next()??, lines.next()??])
}

/// The power and toughness that `printed` is, if it is nothing else.
fn size(printed: &str) -> Option<(i16, i16)> {
    let (power, toughness) = printed.split_once('/')?;
    Some((power.parse().ok()?, toughness.parse().ok()?))
}
