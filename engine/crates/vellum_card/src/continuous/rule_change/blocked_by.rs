//! Which creatures may block an attacker, and how many ([`BlockedBy`]).

use crate::filter::Filter;

/// Which creatures may block the attackers a [`super::Governed::BlockedBy`] names, and how
/// many ([CR 509.1b]): "The defending player checks each creature they control to see whether
/// it's affected by any restrictions (effects that say a creature can't block, or that it
/// can't block unless some condition is met). If any restrictions are being disobeyed, the
/// declaration of blockers is illegal." The filters are read for the controller of the
/// rule's source, and only as blockers are declared, so a blocker whose power or types change
/// afterwards stays blocking.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[derive(Clone, Copy, Debug)]
pub enum BlockedBy {
    /// "Can't be blocked by [filter]": Juggernaut (Walls), Questing Beast (creatures with
    /// power 2 or less). A resolving spell or ability can say it of
    /// `Filter::Chosen(ChosenKind::Color)`, the color that a [`crate::Effect::ChooseValue`]
    /// earlier in the same resolution chose: "It can't be blocked by creatures of that color
    /// this turn." (Skrelv, Defector Mite). The effect keeps the color it began with.
    Matching(&'static Filter),
    /// "Can't be blocked except by [filter]": Treetop Rangers (creatures with flying).
    OnlyMatching(&'static Filter),
    /// "Can't be blocked except by [filter] and creatures in a pile with the chosen label", the
    /// label that [`crate::LeftRight::LabelAttackers`] earlier in the same resolution gave the
    /// attacker: Raging River (creatures with flying). An attacker with several labels is blocked
    /// only by a creature that every one of them allows ([CR 509.1b]).
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    OnlyMatchingOrInPile(&'static Filter),
    /// "Can't be blocked except by N or more creatures": Troll of Khazad-dûm (three). Menace
    /// is the same restriction with two ([CR 702.111b]), and the larger number governs.
    ///
    /// [CR 702.111b]: https://yawgatog.com/resources/magic-rules/#R702111b
    AtLeast(u8),
    /// "Can't be blocked by more than N creatures": Charging Rhino and Stalking Tiger (one).
    /// With a larger minimum, no declaration can block the attacker at all.
    AtMost(u8),
    /// "Can't be blocked by creatures with greater power", compared as blockers are declared:
    /// the Ring's first ability, Prehistoric Pet.
    GreaterPower,
    /// "Creatures with power less than this creature's power can't block it", compared as
    /// blockers are declared: Formation Breaker.
    LesserPower,
    /// "Creatures with power less than this creature's power can't block creatures you control"
    /// ([CR 509.1b]): each blocker is compared with the permanent whose static ability says it,
    /// whichever creature attacks, as blockers are declared. Only a static ability about a group of
    /// attackers says it. Champion of Lambholt.
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    SourceLesserPower,
    /// "Can't be blocked as long as defending player controls a [filter]", landwalk of a
    /// quality no keyword names: Trailblazer's Boots' "nonbasic landwalk" ([CR 702.14c]): "A
    /// creature with landwalk can’t be blocked as long as the defending player controls at
    /// least one land with the specified land type (as in “islandwalk”), with the specified
    /// type or supertype (as in “artifact landwalk”), without the specified type or supertype
    /// (as in “nonbasic landwalk”), or with both the specified type or supertype and the
    /// specified subtype (as in “snow swampwalk”)." The filter is read of the defending
    /// player's permanents.
    ///
    /// [CR 702.14c]: https://yawgatog.com/resources/magic-rules/#R70214c
    DefendingPlayerControls(&'static Filter),
    /// "Can't be blocked unless all creatures defending player controls block it": Tromokratis.
    /// While that player controls a creature that doesn't block the attacker, such as a tapped
    /// one, blocking it is illegal. Only the creatures of the player it attacks count.
    AllDefendingCreatures,
    /// "Can't be blocked unless it's attacking its owner or a permanent its owner controls"
    /// ([CR 509.1b]): evasive while the creature attacks anyone else. Its owner is asked, whoever
    /// controls it or the permanent that says this. Such a permanent is a planeswalker or a battle,
    /// and a battle counts for the player who controls it, not for its protector. Become the Pilot.
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    UnlessAttackingOwner,
    /// "Must be blocked by exactly one creature if able": a requirement ([CR 509.1c]), not a
    /// restriction, obeyed while one creature and no more blocks the attacker. A declaration that
    /// can't obey it, as when the attacker has menace, may block with several creatures or with
    /// none. Said of one attacker, never of the creatures a filter accepts. Nacatl War-Pride.
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    ExactlyOneIfAble,
    /// "Must be blocked by N or more creatures if able": a requirement ([CR 509.1c]), not a
    /// restriction, obeyed while at least that many creatures block the attacker. While too few
    /// can, it asks nothing, and any number of them may block. A card that also says "must be
    /// blocked if able" says that with [`super::Governed::MustBeBlocked`], which one creature obeys.
    /// Said of one attacker, never of the creatures a filter accepts. Gorm the Great.
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    AtLeastIfAble(u8),
}

impl BlockedBy {
    /// "Target creature can't block this creature this turn." The effect remembers the
    /// targeted creature as it resolves, before the declaration of blockers.
    pub const fn targeted_blocker(self) -> Option<crate::Objects> {
        if let Self::Matching(Filter::OneOf(objects)) = self
            && matches!(objects, crate::Objects::Target(_))
        {
            Some(**objects)
        } else {
            None
        }
    }

    /// Whether this is "can't be blocked by creatures of that color", of a color chosen in the
    /// resolution that says it ([`BlockedBy::Matching`]).
    pub const fn names_a_chosen_color(self) -> bool {
        matches!(
            self,
            BlockedBy::Matching(Filter::Chosen(crate::ChosenKind::Color))
        )
    }

    /// Whether this is "can't be blocked by creatures that player controls", of a player chosen in
    /// the resolution that says it ([`BlockedBy::Matching`]). The Black Gate.
    pub const fn names_a_chosen_player(self) -> bool {
        matches!(
            self,
            BlockedBy::Matching(Filter::Whose(crate::Players::Chosen))
        )
    }

    /// Whether the effect that says this remembers what its resolution chose: a color or a player.
    pub const fn remembers_a_choice(self) -> bool {
        self.names_a_chosen_color() || self.names_a_chosen_player()
    }

    /// Whether this restriction is about each blocker on its own rather than about how many
    /// block: [`BlockedBy::Matching`], [`BlockedBy::OnlyMatching`],
    /// [`BlockedBy::OnlyMatchingOrInPile`],
    /// [`BlockedBy::GreaterPower`], [`BlockedBy::LesserPower`], [`BlockedBy::SourceLesserPower`],
    /// [`BlockedBy::DefendingPlayerControls`] and [`BlockedBy::UnlessAttackingOwner`].
    pub const fn is_per_blocker(self) -> bool {
        matches!(
            self,
            BlockedBy::Matching(_)
                | BlockedBy::OnlyMatching(_)
                | BlockedBy::OnlyMatchingOrInPile(_)
                | BlockedBy::GreaterPower
                | BlockedBy::LesserPower
                | BlockedBy::SourceLesserPower
                | BlockedBy::DefendingPlayerControls(_)
                | BlockedBy::UnlessAttackingOwner
        )
    }

    /// The filter this restriction has, if any: of a blocker, or of the defending player's
    /// permanents.
    pub const fn filter(self) -> Option<&'static Filter> {
        match self {
            BlockedBy::Matching(filter)
            | BlockedBy::OnlyMatching(filter)
            | BlockedBy::OnlyMatchingOrInPile(filter)
            | BlockedBy::DefendingPlayerControls(filter) => Some(filter),
            BlockedBy::AtLeast(_)
            | BlockedBy::AtMost(_)
            | BlockedBy::GreaterPower
            | BlockedBy::LesserPower
            | BlockedBy::SourceLesserPower
            | BlockedBy::AllDefendingCreatures
            | BlockedBy::UnlessAttackingOwner
            | BlockedBy::ExactlyOneIfAble
            | BlockedBy::AtLeastIfAble(_) => None,
        }
    }
}

/// [`super::RuleChange::words`] of [`super::Governed::BlockedBy`]. The words of "except by N or more" and
/// "greater power" are those saves hold from before the general entry, so they stay as they were.
pub(super) fn blocked_by_words(by: BlockedBy) -> String {
    match by {
        BlockedBy::GreaterPower => {
            "with creatures that creatures with greater power can't block".to_owned()
        }
        BlockedBy::LesserPower => {
            "with creatures that creatures with less power can't block".to_owned()
        }
        BlockedBy::SourceLesserPower => "with creatures weaker ones can't block".to_owned(),
        BlockedBy::AtLeast(n) => {
            format!("with creatures that can't be blocked by fewer than {n} creatures")
        }
        BlockedBy::AtMost(n) => {
            format!("with creatures that can't be blocked by more than {n} creatures")
        }
        BlockedBy::Matching(_) => "with creatures that some creatures can't block".to_owned(),
        BlockedBy::OnlyMatching(_) | BlockedBy::OnlyMatchingOrInPile(_) => {
            "with creatures that only some creatures can block".to_owned()
        }
        BlockedBy::AllDefendingCreatures => {
            "with creatures that only all of a player's creatures together can block".to_owned()
        }
        BlockedBy::UnlessAttackingOwner => {
            "with creatures that can be blocked only while they attack their owner".to_owned()
        }
        BlockedBy::ExactlyOneIfAble => {
            "with creatures that must be blocked by exactly one creature if able".to_owned()
        }
        BlockedBy::AtLeastIfAble(n) => {
            format!("with creatures that must be blocked by {n} or more creatures if able")
        }
        BlockedBy::DefendingPlayerControls(_) => {
            "with creatures that can't be blocked while defending players control something"
                .to_owned()
        }
    }
}
