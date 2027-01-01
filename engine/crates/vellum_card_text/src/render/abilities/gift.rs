//! Gift's keyword line ([CR 702.174a]), with Oracle's reminder text: "Gift a card (You may
//! promise an opponent a gift as you cast this spell. If you do, when it enters, they draw a
//! card.)" It is said from the casting option and the face's second gift ability
//! ([`Ability::gift`]), whose effect is the gift. The reminder of a permanent says "when it
//! enters" (CR 702.174b), and that of an instant or sorcery says the gift comes "before its
//! other effects" (CR 702.174j), except for an extra turn, which is taken after this one.
//!
//! [CR 702.174a]: https://yawgatog.com/resources/magic-rules/#R702174a

use super::{Ability, Ctx, Effect};
use crate::cost::CastingOption;
use crate::definition::Face;
use crate::render::words::sentence;
use vellum_card::TurnEffect;

/// The gift that `face` offers, as its gift line names it: "a Food" of "Gift a Food (...)".
/// None for a face without gift.
pub fn render_gift(face: &Face) -> Option<String> {
    let line = Ctx::bare(crate::ability::AbilityKind::Spell).gift_line(face)?;
    let (offer, _) = line.split_once(" (")?;
    offer.strip_prefix("Gift ").map(str::to_owned)
}

impl Ctx {
    /// The gift line of `face`, if it lists [`CastingOption::Gift`] and gift's second ability.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only the gifts the rules define have a keyword line"
    )]
    pub(in crate::render) fn gift_line(&mut self, face: &Face) -> Option<String> {
        if !face.casting.contains(&CastingOption::Gift) {
            return None;
        }
        let (gift, permanent) = face.abilities.iter().find_map(Ability::gift)?;
        let (noun, reminder) = match *gift {
            Effect::Draw { .. } => ("a card".to_owned(), String::new()),
            Effect::Turn(TurnEffect::ExtraTurn(..)) => ("an extra turn".to_owned(), String::new()),
            Effect::CreateTokens { token, arrival, .. } => {
                let subtype = token.name.trim_end_matches(" Token");
                let tapped = if arrival.tapped { "tapped " } else { "" };
                let article = if subtype.starts_with(['A', 'E', 'I', 'O', 'U']) && tapped.is_empty()
                {
                    "an"
                } else {
                    "a"
                };
                (
                    format!("{article} {tapped}{subtype}"),
                    predefined_reminder(subtype),
                )
            }
            _ => return None,
        };
        let given = sentence(&self.effect(gift).join(" "));
        let given = given.trim_end_matches('.');
        let when = if permanent { "when it enters, " } else { "" };
        let before = if permanent || matches!(gift, Effect::Turn(TurnEffect::ExtraTurn(..))) {
            ""
        } else {
            " before its other effects"
        };
        Some(format!(
            "Gift {noun} (You may promise an opponent a gift as you cast this spell. If you do, \
             {when}{}{before}.{reminder})",
            lowercase_first(given),
        ))
    }
}

/// What a predefined token is, as a gift's reminder text says it after the gift (see CR
/// 111.10): "It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.""
fn predefined_reminder(subtype: &str) -> String {
    match subtype {
        "Food" => " It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\"",
        "Treasure" => {
            " It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\""
        }
        _ => "",
    }
    .to_owned()
}

fn lowercase_first(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(chars).collect()
    })
}
