//! The abilities that say which cards can be commanders: the keywords that let a card be one of two
//! ([CR 702.124]), which are partner, partner with, choose a Background, Doctor's companion and
//! friends forever, and "This card can be your commander." The Commander module reads them from
//! the Oracle text during deck construction. For a commander that chooses a color, the engine
//! applies the chosen color throughout the game ([`Ability::choose_commander_color`]).
//!
//! [CR 702.124]: https://yawgatog.com/resources/magic-rules/#R702124

use crate::ids::ZoneSet;

use super::{Ability, AbilityKind, OfKind};

/// Which of the keywords of [CR 702.124] a card has, or that it can be a commander ([`Ability::commander_keyword`]).
///
/// [CR 702.124]: https://yawgatog.com/resources/magic-rules/#R702124
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    /// "Rulebreaker — ...", a deck-construction exception that functions before the game begins
    /// ([CR 101.1], [CR 903.5]).
    ///
    /// [CR 101.1]: https://yawgatog.com/resources/magic-rules/#R1011
    /// [CR 903.5]: https://yawgatog.com/resources/magic-rules/#R9035
    Rulebreaker(Rulebreaker),
    /// "If [this] is your commander, choose a color before the game begins. [This] is the chosen
    /// color." ([`Ability::choose_commander_color`]).
    ChosenColor,
    /// "Rather than pay {2} for each previous time, pay this much life that many times"
    /// ([`Ability::commander_tax_paid_in_life`]).
    TaxPaidInLife(u8),
}

/// Which deck-construction exception a `Rulebreaker — ...` ability grants ([CR 101.1],
/// [CR 903.5a], [CR 903.5c], [CR 903.5d]).
///
/// [CR 101.1]: https://yawgatog.com/resources/magic-rules/#R1011
/// [CR 903.5a]: https://yawgatog.com/resources/magic-rules/#R9035a
/// [CR 903.5c]: https://yawgatog.com/resources/magic-rules/#R9035c
/// [CR 903.5d]: https://yawgatog.com/resources/magic-rules/#R9035d
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rulebreaker {
    /// "A deck with this commander can have any land cards."
    AnyLands,
    /// "A deck with this commander can have creature cards with mana value N or greater of any
    /// color identity and any basic land cards."
    CreaturesMvAtLeastAndBasicLands(u8),
    /// "A deck with this commander can have [subtype] cards of any color identity and any basic
    /// land cards."
    SubtypeAndBasicLands(crate::Subtype),
    /// "A deck with this commander can have artifact creature and Equipment cards of any color
    /// identity and any basic land cards."
    ArtifactCreaturesAndEquipmentAndBasicLands,
    /// "If [this] is your commander, the color identity of instant and sorcery cards in your deck
    /// can include one color of your choice not in your commander's color identity, and your deck
    /// can have any basic land cards."
    InstantSorceryOneExtraColorAndBasicLands,
    /// "A deck with this commander has no maximum deck size."
    NoMaximumDeckSize,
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

    /// "If [this] is your commander, choose a color before the game begins. [This] is the chosen
    /// color." ([CR 903.4b]): "that choice applies during deck construction and throughout the
    /// game, even as the commander changes zones. That choice affects the commander's color
    /// identity." The two sentences are linked ([CR 607.2p]): "The second ability refers only to
    /// the choice made as a result of the first ability", so a copy of the commander, for which
    /// nobody chose, is colorless. The rules ask its owner once the companions are revealed.
    /// Clara Oswald.
    ///
    /// [CR 903.4b]: https://yawgatog.com/resources/magic-rules/#R9034b
    /// [CR 607.2p]: https://yawgatog.com/resources/magic-rules/#R6072p
    pub const fn choose_commander_color() -> Ability {
        Ability::commander_keyword(CommanderKeyword::ChosenColor)
    }

    /// Whether this is [`Ability::choose_commander_color`].
    pub const fn chooses_commander_color(&self) -> bool {
        matches!(
            self.commander_keyword_of(),
            Some(CommanderKeyword::ChosenColor)
        )
    }

    /// "Rather than pay {2} for each previous time, pay this much life that many times": Liesa,
    /// Shroud of Dusk. It functions in the command zone, where casting reads it in place of the
    /// mana of the commander tax ([CR 903.8]). The life is an additional cost.
    ///
    /// [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038
    pub const fn commander_tax_paid_in_life(life: u8) -> Ability {
        assert!(life > 0, "the tax is paid with some life");
        Ability::commander_keyword(CommanderKeyword::TaxPaidInLife(life))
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
