//! Who and what can't be attacked, and who can't attack.

use super::super::Ctx;
use crate::Filter;
use crate::Types;
use crate::continuous::Governed;
use crate::continuous::RuleChange;
use crate::continuous::When;
use crate::effect::Objects;
use crate::effect::Players;

impl Ctx {
    /// Who and what can't be attacked, and who can't attack.
    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each rule a card may change"
    )]
    pub(super) fn attack_rule(&mut self, rule: &RuleChange, who: &str) -> String {
        match rule.what {
            Governed::AttackYouOrYourPlaneswalkers(attackers)
            | Governed::AttackYouOrYourPermanents(attackers) => {
                let theirs = if let Governed::AttackYouOrYourPermanents(_) = rule.what {
                    "permanents"
                } else {
                    "planeswalkers"
                };
                if rule.when == When::Never
                    && rule.players != Players::You
                    && matches!(
                        attackers,
                        Objects::All {
                            zone: crate::Zone::Battlefield,
                            filter: Filter::Any,
                        }
                    )
                {
                    let player = self.player(rule.players);
                    return format!("{player} can't attack you or {theirs} you control");
                }
                self.attack_you_restriction(attackers, (who, theirs), rule.when)
            }
            Governed::AttackPlayersOrPlaneswalkers(attackers, attacked) => {
                self.cant_attack_players(attackers, attacked)
            }
            Governed::AttackYou(attackers) => {
                if rule.players == Players::You
                    && let Some(text) = only_attackers(attackers)
                {
                    return text;
                }
                let creatures = self.banned_creatures(attackers);
                // Of the player whom a resolved effect has named: "creatures they control".
                if rule.when == When::Never && rule.players != Players::You {
                    return format!("{creatures} they control can't attack you");
                }
                super::clauses::banned(&creatures, &format!("attack {who}"), rule.when)
            }
            Governed::AttackItsOwner(attackers) => {
                format!("{} can't attack its owner", self.objects(attackers))
            }
            Governed::AttackItsOwnerOrPlaneswalkers(attackers) => {
                format!(
                    "{} can't attack its owner or planeswalkers its owner controls",
                    self.objects(attackers)
                )
            }
            Governed::CannotRepeatDefender => {
                format!(
                    "{} can't attack a player it has already attacked this turn",
                    self.objects(Objects::This)
                )
            }
            Governed::BeAttacked(objects) => {
                format!("{} can't be attacked", self.objects(objects))
            }
            Governed::CantAttackMatchingPlaneswalkers { .. } => {
                self.planeswalkers_protected(rule.what, who)
            }
            Governed::BeAttackedWithPlaneswalkers => self.protected_from_attack(who),
            Governed::PlayerBeAttacked => format!("creatures can't attack {who}"),
            Governed::AttackPlayer(attacked) => {
                format!("{who} can't attack {}", self.player(attacked))
            }
            _ => unreachable!("a rule of another group"),
        }
    }
}

/// "You can't be attacked except by creatures with flying and/or islandwalk": every creature
/// with none of two or more keywords, said the other way round.
fn only_attackers(attackers: Objects) -> Option<String> {
    let Objects::All {
        filter: Filter::All([Filter::Types(Types::CREATURE), rest @ ..]),
        ..
    } = attackers
    else {
        return None;
    };
    let mut keywords = Vec::new();
    for part in rest {
        let &Filter::Not(&Filter::Keywords(keyword)) = part else {
            return None;
        };
        keywords.extend(crate::render::words::keywords(keyword));
    }
    (keywords.len() > 1).then(|| {
        format!(
            "you can't be attacked except by creatures with {}",
            keywords.join(" and/or ")
        )
    })
}
