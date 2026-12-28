//! The abilities that say which cards can be commanders: the keywords that let a card be one of two
//! ([CR 702.124]), which are partner, partner with, choose a Background, Doctor's companion and
//! friends forever, and "This card can be your commander." They work before a Commander game begins, where `vellum_card_names::decks::validate_commander` reads them from the Oracle
//! text, so once a game is dealt they do nothing.
//!
//! [CR 702.124]: https://yawgatog.com/resources/magic-rules/#R702124

use crate::ids::ZoneSet;

use super::{Ability, AbilityKind, OfKind};

/// Which of the keywords of [CR 702.124] a card has, or that it can be a commander ([`Ability::commander_keyword`]).
///
/// [CR 702.124]: https://yawgatog.com/resources/magic-rules/#R702124
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommanderKeyword {
    /// "Partner" ([CR 702.124h]), as Akiri, Line-Slinger and Alena, Kessig Trapper have:
    /// "You may designate two legendary cards as your commander rather than one if each of
    /// them has partner."
    ///
    /// [CR 702.124h]: https://yawgatog.com/resources/magic-rules/#R702124h
    Partner,
    /// "Partner—[text]", a partner ability that pairs only with cards that have the same one
    /// ([CR 702.124i]): the text after the dash, as "Survivors" on Abby, Merciless
    /// Soldier and Ellie, Brick Master.
    ///
    /// [CR 702.124i]: https://yawgatog.com/resources/magic-rules/#R702124i
    PartnerVariant(&'static str),
    /// "Partner with [name]" ([CR 702.124j]), as Amy Pond and Pir, Imaginative Rascal have: it
    /// "represents two abilities". The second is an enters trigger,
    /// [`crate::phrases::partner_with_trigger`], which the face lists right after this one.
    ///
    /// [CR 702.124j]: https://yawgatog.com/resources/magic-rules/#R702124j
    PartnerWith(&'static str),
    /// "Choose a Background" ([CR 702.124k]), as Gut, True Soul Zealot and Abdel Adrian,
    /// Gorion's Ward have.
    ///
    /// [CR 702.124k]: https://yawgatog.com/resources/magic-rules/#R702124k
    ChooseABackground,
    /// "Doctor's companion" ([CR 702.124m]), as Clara Oswald and Amy Pond have.
    ///
    /// [CR 702.124m]: https://yawgatog.com/resources/magic-rules/#R702124m
    DoctorsCompanion,
    /// "Friends forever", as Will the Wise and Eleven, the Mage have: the "partner—Friends
    /// forever" ability of [CR 702.124i], which Oracle prints as "Friends forever".
    ///
    /// [CR 702.124i]: https://yawgatog.com/resources/magic-rules/#R702124i
    FriendsForever,
    /// "[This card] can be your commander.", as Jace, Multiverse Architect says ([CR 903.3a]): "Some
    /// cards have an ability that states the card can be your commander. This ability modifies the
    /// rules for deck construction, and it functions before the game begins."
    ///
    /// [CR 903.3a]: https://yawgatog.com/resources/magic-rules/#R9033a
    CanBeYourCommander,
}

impl Ability {
    /// A keyword that lets a card be one of two commanders ([CR 702.124a]): "Partner abilities
    /// are keyword abilities that modify the rules for deck construction in the Commander
    /// variant (see rule 903), and they function before the game begins." The ability works in no
    /// zone, so the rules of a game never read it. A face lists it where Oracle
    /// prints the keyword. Gut, True Soul Zealot and Abdel Adrian, Gorion's Ward have
    /// choose a Background.
    ///
    /// [CR 702.124a]: https://yawgatog.com/resources/magic-rules/#R702124a
    pub const fn commander_keyword(keyword: CommanderKeyword) -> Ability {
        Ability {
            of_kind: OfKind::Commander(keyword),
            zones: ZoneSet::NONE,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The commander keyword this ability is, if it is one ([`Ability::commander_keyword`]).
    pub const fn commander_keyword_of(&self) -> Option<CommanderKeyword> {
        if let OfKind::Commander(keyword) = self.of_kind {
            Some(keyword)
        } else {
            None
        }
    }
}
