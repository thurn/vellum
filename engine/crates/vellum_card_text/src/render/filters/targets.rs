//! What [`crate::Filter::Targets`] says after a spell's noun: "a spell that targets this creature",
//! "an instant or sorcery spell that targets only a single creature you control", "spells
//! your opponents cast that target this creature".

use super::{Ctx, Kind, Noun};
use crate::effect::{Objects, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// Whether the ability triggers on casting a spell that targets something and names those
    /// targets together ([`Objects::Carried`]) or counts them ([`Ability::counts_spell_targets`]).
    ///
    /// [`Ability::counts_spell_targets`]: crate::Ability::counts_spell_targets
    fn names_every_target_of_the_cast(&self) -> bool {
        let mut named = false;
        if (self.trigger).is_some_and(crate::Trigger::reads_targets_of_a_cast)
            && let Some(ability) = self.ability
        {
            named = ability.counts_spell_targets();
            ability.walk(&mut |node| {
                named |= matches!(node, crate::Node::Objects(Objects::Carried));
            });
        }
        named
    }

    /// Adds "that targets [what]" to `noun`, or "that targets only a single [what]" with
    /// `only`, agreeing with the noun's number.
    pub(super) fn add_targets(&mut self, noun: &mut Noun, what: Recipients, only: bool) {
        let target = self.targeted_by_spell(what, only);
        noun.numbered_suffix(
            format!("that targets {target}"),
            format!("that target {target}"),
        );
    }

    /// What a spell targets: "this creature", "you", "a creature you control", or with
    /// `only` "only a single creature you control".
    pub(in crate::render) fn targeted_by_spell(&mut self, what: Recipients, only: bool) -> String {
        let named = match what {
            // "Only a single creature other than Ivy".
            Recipients::Permanents(Objects::Other(of)) => {
                let named = self.targeted_by_spell(Recipients::Permanents(*of), only);
                return format!("{named} other than {}", self.this_word());
            }
            Recipients::Permanents(Objects::This) => self.this_word(),
            Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }) => {
                let noun = self.noun(filter, Kind::Permanent);
                if only {
                    return format!("only a single {}", noun.singular(Kind::Permanent));
                }
                // "Whenever you cast a spell that targets one or more creatures, those creatures
                // gain flying": the ability names all of them, or says how many there are.
                // "Spells your opponents cast that target one or more commanders you control",
                // where the card says it in those words.
                if self.names_every_target_of_the_cast()
                    || self
                        .wording
                        .is_some_and(|wording| wording.names_one_or_more())
                {
                    return format!("one or more {}", noun.plural(Kind::Permanent));
                }
                noun.indefinite(Kind::Permanent)
            }
            // "If it targets a spell or ability that targets a creature you control".
            Recipients::Permanents(Objects::All {
                zone: Zone::Stack,
                filter: Filter::Targets { what, only: single },
            }) => {
                let target = self.targeted_by_spell(*what, single);
                let article = if only { "only a single" } else { "a" };
                return format!("{article} spell or ability that targets {target}");
            }
            // "This spell costs {2} less to cast if it targets a creature spell."
            Recipients::Permanents(Objects::All {
                zone: Zone::Stack,
                filter,
            }) => {
                let noun = self.noun(filter, Kind::Spell);
                if only {
                    return format!("only a single {}", noun.singular(Kind::Spell));
                }
                noun.indefinite(Kind::Spell)
            }
            // "If it targets a creature card", one in a graveyard.
            Recipients::Permanents(Objects::All {
                zone: Zone::Graveyard,
                filter,
            }) => {
                let kind = Kind::Card(None);
                let noun = self.noun(filter, kind);
                if only {
                    return format!("only a single {}", noun.singular(kind));
                }
                noun.indefinite(kind)
            }
            Recipients::Players(Players::You) => "you".to_owned(),
            Recipients::Players(Players::EachOpponent) => "an opponent".to_owned(),
            Recipients::Players(Players::EachPlayer) => "a player".to_owned(),
            // Infectious Curse's "spells you cast that target enchanted player".
            Recipients::Players(Players::Enchanted) => "enchanted player".to_owned(),
            // "An ability that targets a creature or player".
            Recipients::Both(players, objects) => {
                let creature = self.targeted_by_spell(Recipients::Permanents(objects), false);
                let player = if players == Players::You {
                    "you"
                } else if players == Players::EachOpponent {
                    "opponent"
                } else {
                    "player"
                };
                if only {
                    // "Only a single permanent or player".
                    let bare = creature
                        .split_once(' ')
                        .map_or(&*creature, |(_, rest)| rest);
                    // "Only a single opponent or a single permanent an opponent controls".
                    if players == Players::EachOpponent {
                        return format!("only a single {player} or a single {bare}");
                    }
                    return format!("only a single {bare} or {player}");
                }
                format!("{creature} or {player}")
            }
            // The definition check refuses any other.
            Recipients::Players(_)
            | Recipients::Permanents(_)
            | Recipients::AttackedBy(_)
            | Recipients::PlayersWho(..)
            | Recipients::RandomOpponent
            | Recipients::TargetAndCreatures(_) => "it".to_owned(),
        };
        if only { format!("only {named}") } else { named }
    }
}
