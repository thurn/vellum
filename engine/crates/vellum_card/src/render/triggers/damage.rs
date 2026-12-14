//! The wording of source-side damage triggers: "whenever this creature deals combat damage to
//! a player", "deals noncombat damage to an opponent", "deals combat damage to a creature".

use super::super::filters::{Kind, names_noncreatures};
use super::Ctx;
use crate::effect::Players;
use crate::trigger::{Dealing, DealtTo};

impl Ctx {
    /// What the source does: "deals damage", "deals combat damage to a player", "deals damage
    /// to an opponent", "deals combat damage to a player or planeswalker", "deals combat
    /// damage to a creature".
    pub(super) fn deals_damage_verb(
        &mut self,
        whose: Players,
        dealing: Dealing,
        to: DealtTo,
    ) -> String {
        let damage = match dealing {
            Dealing::Any => "deals damage",
            Dealing::Combat => "deals combat damage",
            Dealing::Noncombat => "deals noncombat damage",
        };
        let planeswalker = match to {
            DealtTo::Anything => return damage.to_owned(),
            DealtTo::Permanent(filter) => {
                let permanent = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                return format!("{damage} to {permanent}");
            }
            DealtTo::Player => "",
            DealtTo::PlayerOrPlaneswalker if whose == Players::EachPlayer => " or planeswalker",
            DealtTo::PlayerOrPlaneswalker if whose == Players::You => {
                " or a planeswalker you control"
            }
            DealtTo::PlayerOrPlaneswalker => " or a planeswalker they control",
        };
        let (whom, _) = self.trigger_player(whose);
        format!("{damage} to {whom}{planeswalker}")
    }
}

/// What "that creature" names under a damage trigger: the source, or the damaged permanent
/// when the recipient is a permanent ("tap that creature").
pub(super) fn damaged(to: DealtTo) -> &'static str {
    match to {
        DealtTo::Permanent(filter) if names_noncreatures(filter) == Some(true) => {
            "that permanent"
        }
        DealtTo::Anything
        | DealtTo::Player
        | DealtTo::PlayerOrPlaneswalker
        | DealtTo::Permanent(_) => "that creature",
    }
}
