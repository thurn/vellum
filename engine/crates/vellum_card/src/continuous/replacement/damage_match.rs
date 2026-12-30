//! Which damage a replacement that changes the amount of damage applies to.

use crate::effect::Recipients;
use crate::filter::Filter;

/// Which damage a damage-changing replacement ([`crate::Replaced::Damage`]) applies to, read
/// for the controller of the permanent with the ability. Furnace of Rath applies to any damage
/// ([`DamageMatch::ANY`]); Fiery Emancipation to damage "a source you control" would deal;
/// Torbran, Thane of Red Fell to damage "a red source you control would deal to an opponent or
/// a permanent an opponent controls".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DamageMatch {
    /// The source that would deal the damage: "a source you control" (Fiery Emancipation), "a
    /// red source you control" (Torbran). A source that has left the battlefield while
    /// its ability waited or was on the stack is read as it last existed there (see CR 608.2h).
    pub source: Filter,
    /// Who would be dealt it, `None` being any player or permanent. Torbran's is
    /// [`Recipients::Both`] of [`crate::Players::EachOpponent`] and the permanents an opponent
    /// controls. "The chosen player or a permanent they control" is
    /// [`crate::Players::Chosen`], the player the permanent with the ability chose as it entered. The permanents are [`crate::Objects::All`] on the battlefield, or
    /// [`crate::Objects::Other`] of those, all but the permanent with the ability; the engine's
    /// card table refuses any other recipients.
    pub to: Option<Recipients>,
    /// `Some(true)` for "combat damage", `Some(false)` for "noncombat damage", `None` for both.
    pub combat: Option<bool>,
}

impl DamageMatch {
    /// Any damage any source would deal to any player or permanent: Furnace of Rath's "If a
    /// source would deal damage to a permanent or player".
    pub const ANY: DamageMatch = DamageMatch {
        source: Filter::Any,
        to: None,
        combat: None,
    };

    /// "If a source controlled by one of the chosen players would deal damage to the other chosen
    /// player or a permanent that player controls", of the two players the permanent with the
    /// ability chose as it entered ([`crate::ChosenKind::TwoPlayers`]). "The other" is the one who
    /// doesn't control the source, so it works in both directions and never on a player's own
    /// things. The engine reads the pair in this combination alone. Bitter Feud.
    pub const BETWEEN_CHOSEN_PLAYERS: DamageMatch = DamageMatch {
        source: Filter::Whose(&crate::Players::OneOfChosen),
        to: Some(Recipients::Both(
            crate::Players::OtherChosen,
            crate::Objects::All {
                zone: crate::Zone::Battlefield,
                filter: Filter::Whose(&crate::Players::OtherChosen),
            },
        )),
        combat: None,
    };

    /// The filter of the permanents where it is about damage to any player or to a permanent of a
    /// kind, whoever controls it: "a player or battle" (Rankle and Torbran).
    pub const fn players_and_kind(&self) -> Option<Filter> {
        match self.to {
            Some(Recipients::Both(
                crate::Players::EachPlayer,
                crate::Objects::All {
                    zone: crate::Zone::Battlefield,
                    filter,
                },
            )) => Some(filter),
            _ => None,
        }
    }
}
