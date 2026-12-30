//! The lines of the abilities that let a card be a commander or one of two
//! ([CR 702.124]), with Oracle's reminder text.
//!
//! [CR 702.124]: https://yawgatog.com/resources/magic-rules/#R702124

use super::{Ability, Ctx};
use crate::ability::{CommanderKeyword, Rulebreaker};

impl Ctx {
    /// "Partner", "Partner—Character select", "Partner with Rory Williams (When this creature
    /// enters, ...)", "Choose a Background (...)", "Doctor's companion (...)" or "Friends
    /// forever (...)", of an ability [`Ability::commander_keyword`] makes.
    pub(super) fn commander_line(&self, ability: &Ability, reminder: bool) -> Option<String> {
        let (keyword, note) = match ability.commander_keyword_of()? {
            CommanderKeyword::Partner => (
                "Partner".to_owned(),
                "You can have two commanders if both have partner.".to_owned(),
            ),
            CommanderKeyword::PartnerVariant(text) => {
                return Some(format!("Partner\u{2014}{text}"));
            }
            CommanderKeyword::CanBeYourCommander => {
                return Some(crate::render::words::capitalized(&format!(
                    "{} can be your commander.",
                    self.this
                )));
            }
            CommanderKeyword::ChosenColor => {
                return Some(format!(
                    "If {} is your commander, choose a color before the game begins. {} is the \
                     chosen color.",
                    self.this,
                    crate::render::words::capitalized(&self.this)
                ));
            }
            CommanderKeyword::TaxPaidInLife(life) => {
                return Some(format!(
                    "Rather than pay {{2}} for each previous time you've cast {} from the command \
                     zone this game, pay {life} life that many times.",
                    self.this
                ));
            }
            CommanderKeyword::Rulebreaker(rule) => {
                return Some(format!(
                    "Rulebreaker \u{2014} {}",
                    rulebreaker_text(rule, &self.this)
                ));
            }
            CommanderKeyword::PartnerWith(name) => (
                format!("Partner with {name}"),
                format!(
                    "When {} enters, target player may put {} into their hand from their \
                     library, then shuffle.",
                    self.this,
                    short_name(name)
                ),
            ),
            CommanderKeyword::ChooseABackground => (
                "Choose a Background".to_owned(),
                "You can have a Background as a second commander.".to_owned(),
            ),
            CommanderKeyword::DoctorsCompanion => (
                "Doctor's companion".to_owned(),
                "You can have two commanders if the other is the Doctor.".to_owned(),
            ),
            CommanderKeyword::FriendsForever => (
                "Friends forever".to_owned(),
                "You can have two commanders if both have friends forever.".to_owned(),
            ),
        };
        Some(if reminder {
            format!("{keyword} ({note})")
        } else {
            keyword
        })
    }
}

/// Whether the line of this ability says the ability the face lists after it too: partner
/// with's line says its enters trigger ([`crate::phrases::partner_with_trigger`]),
/// soulbond's says [`Ability::soulbond_other`], and champion's says [`Ability::champion_return`].
pub(crate) fn says_the_next(ability: &Ability) -> bool {
    matches!(
        ability.commander_keyword_of(),
        Some(CommanderKeyword::PartnerWith(_))
    ) || ability.is_soulbond()
        || ability.is_champion()
}

fn rulebreaker_text(rule: Rulebreaker, this: &str) -> String {
    match rule {
        Rulebreaker::AnyLands => "A deck with this commander can have any land cards.".to_owned(),
        Rulebreaker::CreaturesMvAtLeastAndBasicLands(mv) => format!(
            "A deck with this commander can have creature cards with mana value {mv} or greater \
             of any color identity and any basic land cards."
        ),
        Rulebreaker::SubtypeAndBasicLands(subtype) => format!(
            "A deck with this commander can have {} cards of any color identity and any basic \
             land cards.",
            subtype.name()
        ),
        Rulebreaker::ArtifactCreaturesAndEquipmentAndBasicLands => {
            "A deck with this commander can have artifact creature and Equipment cards of any \
             color identity and any basic land cards."
                .to_owned()
        }
        Rulebreaker::InstantSorceryOneExtraColorAndBasicLands => format!(
            "If {this} is your commander, the color identity of instant and sorcery cards in your \
             deck can include one color of your choice not in your commander's color identity, \
             and your deck can have any basic land cards."
        ),
        Rulebreaker::NoMaximumDeckSize => {
            "A deck with this commander has no maximum deck size.".to_owned()
        }
    }
}

/// The name partner with's reminder text calls the other card by: its first word, as "Rory"
/// of "Rory Williams" and "Pir" of "Pir, Imaginative Rascal".
pub(super) fn short_name(name: &str) -> &str {
    let end = name.find([' ', ',']).unwrap_or(name.len());
    &name[..end]
}
