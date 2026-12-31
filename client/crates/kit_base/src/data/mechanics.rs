//! The sounds of the mechanics' records, `data/client/mechanics/<name>.json`. The rest of a
//! record is read by the checks and not by the client.

use serde::Deserialize;

/// The sound of one event of one mechanic.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub mechanic: String,
    pub event: String,
    /// At least one, in the record's order. The first one says how the whole sound ranks
    /// against other sounds.
    pub layers: Vec<Layer>,
}

/// One base sound of a recipe and how it plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    /// The base sound, by its place in the names the records were read with.
    pub base: usize,
    /// In semitones above the file's pitch.
    pub pitch: f32,
    /// In decibels over the base sound's own level.
    pub gain: f32,
    /// How long after the event is asked for the layer starts, in milliseconds.
    pub at_ms: u32,
}

#[derive(Deserialize)]
struct Record {
    name: String,
    events: Vec<Event>,
}

#[derive(Deserialize)]
struct Event {
    on: String,
    sound: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    base: String,
    pitch: f32,
    gain: f32,
    at_ms: u32,
}

/// The recipes of the records `files`, each a name and its text. `bases` names the sounds a
/// layer can use.
///
/// # Errors
///
/// When a record does not parse, or an event has no layer or names a sound `bases` lacks.
pub fn parse<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
    bases: &[&str],
) -> Result<Vec<Recipe>, String> {
    let mut recipes = Vec::new();
    for (file, text) in files {
        let failed = |error: &str| format!("mechanics/{file}.json: {error}");
        let record: Record =
            serde_json::from_str(text).map_err(|error| failed(&error.to_string()))?;
        for event in record.events {
            if event.sound.is_empty() {
                return Err(failed(&format!("{} has no sound", event.on)));
            }
            let layers = event
                .sound
                .into_iter()
                .map(|entry| {
                    let base = bases
                        .iter()
                        .position(|name| *name == entry.base)
                        .ok_or_else(|| failed(&format!("no base sound {}", entry.base)))?;
                    Ok(Layer {
                        base,
                        pitch: entry.pitch,
                        gain: entry.gain,
                        at_ms: entry.at_ms,
                    })
                })
                .collect::<Result<_, String>>()?;
            recipes.push(Recipe {
                mechanic: record.name.clone(),
                event: event.on,
                layers,
            });
        }
    }
    Ok(recipes)
}
