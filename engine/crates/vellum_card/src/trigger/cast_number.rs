//! Which cast of a turn a trigger on casting a spell listens for.

/// Which cast this turn a trigger listens for. By [`CastNumber::InTurn`],
/// [`CastNumber::ByCaster`] and [`CastNumber::ByCasterAtLeast`] all spells count, even ones that
/// don't pass the trigger's filter. A trigger on casting or copying a spell
/// ([`crate::TriggerEvent::CastsOrCopies`]) asks it of the casts alone, since a copy of a spell
/// isn't cast ([CR 707.10](https://yawgatog.com/resources/magic-rules/#R70710)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CastNumber {
    /// "The fourth spell of a turn": count the casts of every player together.
    InTurn(u8),
    /// "Their first spell each turn": count the event's caster's spells separately.
    ByCaster(u8),
    /// "Your first Human creature spell each turn": count the event's caster's spells that the
    /// trigger's own filter accepts, each judged as it became cast. One that was countered
    /// counts, and so does one cast before the ability's source was on the battlefield.
    ByCasterMatching(u8),
    /// "Whenever an opponent casts an instant spell other than the first instant spell that player
    /// casts each turn" (2): this spell of the event's caster's that the trigger's own filter
    /// accepts and each later one, counted as [`CastNumber::ByCasterMatching`] counts them.
    /// Ichneumon Druid.
    ByCasterMatchingAtLeast(u8),
    /// "A spell other than the first spell they cast each turn" (2): this spell of the event's
    /// caster's and each later one. One cast before the ability's source was on the battlefield
    /// counts.
    ByCasterAtLeast(u8),
    /// "The first noncreature spell of a turn": count together the spells of every player that the
    /// trigger's own filter accepts, each judged as it became cast and read for its caster. One
    /// that was countered counts, and so does one cast before the ability's source was on the
    /// battlefield. Nullstone Gargoyle.
    InTurnMatching(u8),
    /// "The first spell you cast each turn that mana from a Treasure was spent to cast": count the
    /// event's caster's spells paid with mana from that subtype ([`crate::Tally::SpellsPaidFrom`]).
    ByCasterPaidFrom(u8, crate::Subtype),
}

impl CastNumber {
    /// The number of the cast it names, or of the first of them.
    pub const fn number(self) -> u8 {
        match self {
            CastNumber::InTurn(n)
            | CastNumber::ByCaster(n)
            | CastNumber::ByCasterMatching(n)
            | CastNumber::ByCasterMatchingAtLeast(n)
            | CastNumber::ByCasterAtLeast(n)
            | CastNumber::InTurnMatching(n)
            | CastNumber::ByCasterPaidFrom(n, _) => n,
        }
    }

    /// Whether it counts only the spells that the trigger's own filter accepts.
    pub const fn counts_matching(self) -> bool {
        matches!(
            self,
            CastNumber::ByCasterMatching(_)
                | CastNumber::ByCasterMatchingAtLeast(_)
                | CastNumber::InTurnMatching(_)
        )
    }
}
