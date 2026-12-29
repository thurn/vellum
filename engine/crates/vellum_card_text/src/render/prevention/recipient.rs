//! Naming the recipient of a damage prevention or replacement, and the counter-placing
//! damage replacement helper.

use super::super::Ctx;
use super::super::chosen;
use super::super::filters::Kind;
use super::super::words::with_article;
use crate::characteristics::Types;
use crate::counter::CounterKind;
use crate::effect::{Objects, Players, Recipients};
use crate::filter::Filter;

/// Whether `objects` are all battles, whoever controls or protects them.
pub(super) fn of_any_battle(objects: Objects) -> bool {
    matches!(objects, Objects::All { filter, .. } if filter == Filter::Types(Types::BATTLE))
}

impl Ctx {
    /// A single recipient of damage: "you", "an opponent", "a player", "that player", "a
    /// permanent or player", "a permanent that player controls", or "the chosen player or a
    /// permanent they control".
    pub(in crate::render) fn one_recipient(&mut self, to: Recipients) -> String {
        let player = |players: Players| {
            if players == Players::You {
                "you"
            } else if players == Players::EachOpponent {
                "an opponent"
            } else if players == Players::ThatPlayer {
                "that player"
            } else if players == Players::Enchanted {
                "enchanted player"
            } else if players == Players::Chosen {
                chosen::PLAYER
            } else {
                "a player"
            }
            .to_owned()
        };
        let mut permanent = |objects: Objects| {
            if let Objects::All { filter, .. } = objects {
                if filter == Filter::Whose(&Players::ThatPlayer) {
                    return "a permanent that player controls".to_owned();
                }
                self.noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent)
            } else if matches!(objects, Objects::This | Objects::AttachedTo) {
                self.one_damaged(objects)
            } else if let Objects::Other(&Objects::All { filter, .. }) = objects {
                // "Other creatures you control", all of them.
                format!(
                    "other {}",
                    self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
                )
            } else {
                "a permanent".to_owned()
            }
        };
        match to {
            Recipients::Players(players) | Recipients::PlayersWho(players, _) => player(players),
            Recipients::Permanents(objects) | Recipients::AttackedBy(objects) => permanent(objects),
            Recipients::TargetAndCreatures(spec) => permanent(Objects::Target(spec)),
            Recipients::RandomOpponent => "a random opponent".to_owned(),
            // The permanents are said to be theirs, after the player is named once.
            Recipients::Both(
                Players::Chosen,
                Objects::All {
                    filter: Filter::Whose(&Players::Chosen),
                    ..
                },
            ) => format!("{} or a permanent they control", chosen::PLAYER),
            Recipients::Both(players, objects) => {
                let permanents = permanent(objects);
                // "A player or battle", of any battle.
                let permanents = if of_any_battle(objects) {
                    "battle"
                } else {
                    &permanents
                };
                format!("{} or {permanents}", player(players))
            }
        }
    }
}

/// "If a source would deal damage to you, prevent that damage and put an incarnation counter on
/// this enchantment" ([`crate::Rewrite::PreventAndPutCounter`]).
pub(in crate::render) fn prevented_for_a_counter(
    whom: &str,
    this: &str,
    kind: CounterKind,
) -> String {
    let counter = with_article(kind.name());
    format!(
        "if a source would deal damage to {whom}, prevent that damage and put {counter} counter \
         on {this}"
    )
}
