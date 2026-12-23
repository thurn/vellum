//! The station symbols under an inspected permanent, by whether its charge counters reach them.

use kit_base::tokens::{color, type_style};
use kit_ui::element::{Element, text};
use vellum_protocol::protocol::ObjectView;

/// The station symbols of a permanent, a text each, at full strength once reached and dim
/// before. Each says what the face prints of it, "6+ | Flying", with the abilities in the
/// paragraphs under it ([CR 722.2a]), or only "6+" when the face prints no such symbol.
///
/// [CR 722.2a]: https://yawgatog.com/resources/magic-rules/#R7222a
pub(super) fn lines(
    object: &ObjectView,
    rules: Option<&str>,
    inner: f32,
) -> impl Iterator<Item = Element> {
    let symbols = object.station.iter().flat_map(|on| &on.symbols);
    symbols.map(move |symbol| {
        let mark = format!("{}+", symbol.threshold);
        let printed = rules.and_then(|rules| printed_text(rules, &mark));
        text(printed.as_deref().unwrap_or(&mark))
            .style(type_style::BODY)
            .color(if symbol.reached {
                color::TEXT
            } else {
                color::TEXT_DIM
            })
            .max_width(inner)
    })
}

/// The paragraphs of `rules` from the one that begins with the station symbol `mark` to the next
/// symbol.
fn printed_text(rules: &str, mark: &str) -> Option<String> {
    let symbol = |line: &str| {
        let (mark, _) = line.split_once(" | ")?;
        let digits = mark.strip_suffix('+')?;
        (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then(|| mark.to_owned())
    };
    let mut lines = rules
        .lines()
        .skip_while(|line| symbol(line).as_deref() != Some(mark));
    let mut said = lines.next()?.to_owned();
    for line in lines.take_while(|line| symbol(line).is_none()) {
        said.push('\n');
        said.push_str(line);
    }
    Some(said)
}

#[cfg(test)]
mod tests {
    use super::printed_text;

    /// A symbol's text runs to the next symbol, so each of a card's thresholds has its own.
    #[test]
    fn each_symbol_has_the_paragraphs_under_it() {
        let rules = "Station\n3+ | Flying\n12+ | Haste\nOther creatures have haste.";
        assert_eq!(printed_text(rules, "3+").as_deref(), Some("3+ | Flying"));
        assert_eq!(
            printed_text(rules, "12+").as_deref(),
            Some("12+ | Haste\nOther creatures have haste.")
        );
        assert_eq!(printed_text(rules, "2+"), None);
    }
}
