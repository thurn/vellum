//! What a creature counts as when it saddles or crews, when not its power ([`CrewPower`]).

/// What the creatures a [`super::Governed::CrewsWith`] names add to the total power that a saddle
/// or a crew cost asks for, in place of their power ([CR 702.122a]): "Crew N" means "Tap any
/// number of other untapped creatures you control with total power N or greater: This permanent
/// becomes an artifact creature until end of turn."
///
/// Several apply together ([CR 609.4a]): "If one 'as though' effect satisfies the requirements
/// for another 'as though' effect, then both effects will apply." So every
/// [`CrewPower::Plus`] is added, to the toughness where [`CrewPower::Toughness`] says so, and a
/// crew cost adds every [`CrewPower::PlusToCrew`] and reads [`CrewPower::ToughnessToCrew`] as well.
/// Every [`CrewPower::Times`] multiplies the creature's power, never the toughness it crews with
/// instead or what a [`CrewPower::Plus`] adds.
///
/// [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
/// [CR 609.4a]: https://yawgatog.com/resources/magic-rules/#R6094a
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrewPower {
    /// "As though its power were N greater": Cloudspire Captain, the Pilot tokens of Aetherdrift.
    Plus(u8),
    /// "Crews Vehicles as though its power were N greater", without a word about Mounts: Hotshot
    /// Mechanic, the Pilot tokens of Kamigawa: Neon Dynasty. A saddle cost doesn't count it
    /// ([CR 609.4]): "This applies only to the stated effect."
    ///
    /// [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
    PlusToCrew(u8),
    /// "Using its toughness rather than its power": Interface Ace.
    Toughness,
    /// "Crews Vehicles using its toughness rather than its power", without a word about Mounts:
    /// Giant Ox. It saddles with its power ([CR 609.4]): "This applies only to the stated effect."
    ///
    /// [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
    ToughnessToCrew,
    /// "Crews Vehicles as though its power were tripled", with 3, without a word about Mounts:
    /// Sulu, Heroic Helmsman. A saddle cost doesn't count it ([CR 609.4]): "This applies only to the
    /// stated effect."
    ///
    /// [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
    Times(u8),
}

impl CrewPower {
    /// What the rule change says of the creatures, in the words of the messages about a rule.
    pub(super) fn words(self) -> String {
        match self {
            CrewPower::Plus(n) => {
                format!(
                    "with creatures that saddle and crew as though their power were {n} greater"
                )
            }
            CrewPower::PlusToCrew(n) => {
                format!("with creatures that crew as though their power were {n} greater")
            }
            CrewPower::Toughness => {
                "with creatures that saddle and crew using their toughness".to_owned()
            }
            CrewPower::ToughnessToCrew => {
                "with creatures that crew using their toughness".to_owned()
            }
            CrewPower::Times(n) => {
                format!("with creatures that crew as though their power were {n} times as great")
            }
        }
    }
}
