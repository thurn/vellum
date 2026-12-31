//! `just client words`: how many English words each shape of prompt puts on screen, so that
//! a change which adds text to a prompt shows in the diff of `data/client/prompt-words.json`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use vellum_messages::{Arg, ModuleMessage, Msg};
use vellum_protocol::prompt::{PromptView, ShapeBody, shape_name};
use vellum_protocol::protocol::{Side, Status};
use vellum_words::Words;

use super::Printed;
use super::options::{Options, Usage};
use crate::{data, pages};

/// The switch that writes the counts file.
pub(super) const UPDATE: &str = "--update";

/// The counts file, in the client's data folder.
pub const FILE: &str = "prompt-words.json";

/// What stands for inserted text while a message is formatted. It is no letter, and a word
/// that holds it is not counted, so "{ $player }'s" adds nothing.
const INSERTED: char = '\u{FFFC}';

/// The English words of `message` itself. What is inserted as a literal (a card's or a
/// player's name, a mana cost, the rules text of a card) adds none, and neither do numbers
/// and mana symbols written into the message.
pub fn count(words: &Words, message: &Msg) -> u32 {
    let text = words.format(&blanked(message));
    let mut count = 0;
    for token in text.split_whitespace() {
        // Mana symbols that a message writes itself, such as "{2}".
        let mut symbol = false;
        let mut lettered = false;
        for letter in token.chars() {
            match letter {
                '{' => symbol = true,
                '}' => symbol = false,
                _ => lettered |= !symbol && letter.is_alphabetic(),
            }
        }
        count += u32::from(lettered && !token.contains(INSERTED));
    }
    count
}

/// `message` with everything inserted into it as a literal replaced by [`INSERTED`]. Numbers
/// stay, since they pick a message's plural.
fn blanked(message: &Msg) -> Msg {
    let blank = |arg: &Arg| match arg {
        Arg::Number(number) => Arg::Number(*number),
        Arg::Text(_) => Arg::Text(INSERTED.to_string()),
        Arg::Msg(nested) => Arg::Msg(Box::new(blanked(nested))),
    };
    match message {
        Msg::Id(id, args) => Msg::Id(
            *id,
            args.iter().map(|(name, arg)| (*name, blank(arg))).collect(),
        ),
        Msg::Module(message) => Msg::Module(Box::new(ModuleMessage {
            module: message.module.clone(),
            id: message.id.clone(),
            args: message
                .args
                .iter()
                .map(|(name, arg)| (name.clone(), blank(arg)))
                .collect(),
        })),
        // Final text is data.
        Msg::Literal(text) if text.is_empty() => Msg::default(),
        Msg::Literal(_) => Msg::literal(INSERTED.to_string()),
    }
}

/// The words of `prompt` that the client shows: its title and subtitle, its buttons with
/// their captions, and the captions over its choices and piles. The entries of a list and
/// the modes of a card are the game's data and rules text, not the prompt's words.
pub fn prompt_count(words: &Words, prompt: &PromptView) -> u32 {
    let mut messages = vec![&prompt.title, &prompt.subtitle];
    let displays = match &prompt.body {
        ShapeBody::Mode {
            piles, displays, ..
        } => {
            messages.extend(piles.iter().map(|pile| &pile.label));
            displays.as_slice()
        }
        ShapeBody::Split { piles } => {
            messages.extend(piles.iter().map(|pile| &pile.label));
            &[]
        }
        // What the two ends of the row are called.
        ShapeBody::Order { .. } => {
            messages.extend(&prompt.words.piles);
            &[]
        }
        _ => &[],
    };
    for button in &prompt.buttons {
        // A way with a caption over its face shows the caption in place of its label.
        let captioned = displays.iter().any(|display| {
            display.button == button.id && !display.label_below && !display.captions.is_empty()
        });
        if !captioned {
            messages.push(&button.label);
        }
        messages.push(&button.caption);
    }
    for caption in displays.iter().flat_map(|display| &display.captions) {
        messages.extend([&caption.heading, &caption.name]);
    }
    messages
        .into_iter()
        .map(|message| count(words, message))
        .sum()
}

/// The words of each shape of prompt `data/client/screens.json` names, by shape: those of
/// the first prompt of the shape that its recording shows the first seat.
pub fn counts() -> Result<BTreeMap<String, u32>, String> {
    let path = data::directory().join("screens.json");
    let text = std::fs::read_to_string(&path)
        .map_err(|error| format!("read {}: {error}", path.display()))?;
    let screens: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    let shapes = screens["prompt_shapes"]
        .as_object()
        .ok_or_else(|| format!("{} has no prompt_shapes", path.display()))?;
    let words = Words::english();
    let mut counts = BTreeMap::new();
    for (shape, recording) in shapes {
        let recording = recording
            .as_str()
            .ok_or_else(|| format!("{shape} names no recording"))?;
        let messages = pages::shared_recording(recording, Side::YOU)?;
        let views = messages
            .views()
            .map_err(|why| format!("{recording}: {why}"))?;
        let count = views
            .iter()
            .find_map(|update| match &update.view.status {
                Status::Deciding { decision }
                    if decision.prompt.body.shape().map(shape_name) == Some(shape.as_str()) =>
                {
                    Some(prompt_count(&words, &decision.prompt))
                }
                _ => None,
            })
            .ok_or_else(|| format!("{recording} shows no {shape} prompt"))?;
        counts.insert(shape.clone(), count);
    }
    Ok(counts)
}

/// `counts` as the counts file writes them, sorted by name.
pub fn file_text(counts: &BTreeMap<String, u32>) -> String {
    let lines: Vec<String> = counts
        .iter()
        .map(|(shape, count)| format!("  {}: {count}", serde_json::Value::from(shape.as_str())))
        .collect();
    format!("{{\n{}\n}}\n", lines.join(",\n"))
}

fn file() -> PathBuf {
    data::directory().join(FILE)
}

pub(super) fn run(options: &Options) -> Result<Printed, Usage> {
    let counts = counts().map_err(Usage)?;
    let mut out = "just client words\n".to_owned();
    for (shape, count) in &counts {
        let _ = writeln!(out, "{count:4}  {shape}");
    }
    if options.switch(UPDATE) {
        let path = file();
        std::fs::write(&path, file_text(&counts))
            .map_err(|error| Usage(format!("write {}: {error}", path.display())))?;
        let _ = writeln!(out, "wrote {}", path.display());
    }
    Ok(Printed::text(out))
}
