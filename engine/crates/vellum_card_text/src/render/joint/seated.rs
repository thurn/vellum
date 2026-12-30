//! The words of what depends on who sits where: the opponent to your left
//! ([`Players::NextSeated`]) and permanents that go around the table
//! ([`ChoiceEffect::RotateNonlands`]). And of two choices that go from player to player
//! ([`JointChoice::DistinctPlayers`], [`JointChoice::NoStrongerThanYours`]).

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{counted, list};
use crate::CounterKind;
use crate::Node;
use crate::effect::{Amount, ChoiceEffect, Condition, Effect, JointChoice, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

/// "Left" or "right", in lower case.
pub(in crate::render) const fn side(left: bool) -> &'static str {
    if left { "left" } else { "right" }
}

impl Ctx {
    /// "The opponent to your left", and "that player" after a target that says so.
    pub(in crate::render) fn seated_beside(&mut self, of: Players, left: bool) -> String {
        let named = self.targets.iter().any(|spec| {
            let mut names = false;
            spec.filter.walk(&mut |node| {
                names |= matches!(
                    node,
                    Node::Filter(Filter::Whose(Players::NextSeated(other, side)))
                        if **other == of && *side == left
                );
            });
            names
        });
        if named {
            "that player".to_owned()
        } else {
            self.seat_beside(of, left)
        }
    }

    /// "The opponent to your left".
    pub(in crate::render) fn seat_beside(&mut self, of: Players, left: bool) -> String {
        let side = side(left);
        if of == Players::You {
            format!("the opponent to your {side}")
        } else {
            format!("the player to {} {side}", self.possessive(of))
        }
    }

    /// "Each player gains control of all nonland permanents other than Aminatou controlled by the
    /// next player in the chosen direction."
    pub(in crate::render) fn rotated_nonlands(&mut self, way: &str) -> String {
        let this = self.objects(Objects::This);
        self.plural = true;
        format!(
            "each player gains control of all nonland permanents other than {this} controlled by \
             the next player {way}"
        )
    }

    /// "Choose left or right. Each player gains control of ..." where each option is one direction.
    pub(in crate::render) fn rotated_either_way(
        &mut self,
        options: &[Effect],
    ) -> Option<Vec<String>> {
        let mut ways = Vec::with_capacity(options.len());
        for option in options {
            let Effect::Choice(ChoiceEffect::RotateNonlands(left)) = *option else {
                return None;
            };
            ways.push(side(left).to_owned());
        }
        Some(vec![
            format!("choose {}", list(&ways, "or")),
            self.rotated_nonlands("in the chosen direction"),
        ])
    }

    /// "Choose a player. They put two +1/+1 counters on a creature they control. Choose a second
    /// player to draw a card. Then choose a third player to create two Treasure tokens."
    pub(in crate::render) fn distinct_players(&mut self, effects: &[Effect]) -> String {
        const NTH: [&str; 5] = ["a", "a second", "a third", "a fourth", "a fifth"];
        let mut said = Vec::with_capacity(effects.len());
        for (i, effect) in effects.iter().enumerate() {
            let nth = NTH.get(i).copied().unwrap_or("another");
            // The player who puts counters is the subject of a sentence of their own.
            if let Effect::Choice(ChoiceEffect::Joint(JointChoice::CountersOnChosen {
                players: Players::ThatPlayer,
                among,
                own: true,
                kind,
                count,
                ..
            })) = *effect
            {
                let put = self.counters_on_chosen(among, kind, count);
                said.push(format!("choose {nth} player. They put {put}"));
                continue;
            }
            let what = super::as_each(&self.effect(effect));
            let then = if i > 0 && i + 1 == effects.len() {
                "then "
            } else {
                ""
            };
            said.push(format!("{then}choose {nth} player to {what}"));
        }
        said.join(". ")
    }

    /// "Two +1/+1 counters on a creature they control" ([`JointChoice::CountersOnChosen`]).
    pub(in crate::render) fn counters_on_chosen(
        &mut self,
        among: Filter,
        kind: CounterKind,
        count: u8,
    ) -> String {
        let one = self.one_permanent(among);
        let counters = counters(kind, count);
        format!("{counters} on {one} they control")
    }

    /// "Each player chooses a nonland permanent and puts a doom counter on it"
    /// ([`JointChoice::CountersOnChosen`] of anyone's permanents).
    pub(in crate::render) fn chooses_for_counters(
        &mut self,
        players: Players,
        among: Filter,
        kind: CounterKind,
        count: u8,
    ) -> String {
        let puts = if players == Players::You {
            "put"
        } else {
            "puts"
        };
        self.clause(players, ("choose", "chooses"), |c| {
            let one = c.one_permanent(among);
            let counters = counters(kind, count);
            format!("{one} and {puts} {counters} on it")
        })
    }

    fn one_permanent(&mut self, among: Filter) -> String {
        self.noun(among, Kind::Permanent)
            .indefinite(Kind::Permanent)
    }

    /// "You mill a card, then return that card from your graveyard to your hand unless that player
    /// pays 3 life": what one card milled for each of several players becomes.
    pub(in crate::render) fn milled_for_that_player(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Mill {
                player: Players::You,
                count: Amount::Fixed(1),
                ..
            },
            unless @ Effect::Unless {
                effect:
                    Effect::ReturnToHand(Objects::Matching(
                        Objects::Milled,
                        Filter::InZone(Zone::Graveyard),
                    )),
                player: Players::ThatPlayer,
                ..
            },
        ] = effects
        else {
            return None;
        };
        let clause = self.effect(unless).join(". ");
        let (_, pays) = clause.split_once(" unless ")?;
        Some(vec![format!(
            "you mill a card, then return that card from your graveyard to your hand unless {pays}"
        )])
    }

    /// "Choose a creature you control, then each opponent chooses a creature they control with equal
    /// or lesser power".
    pub(in crate::render) fn no_stronger(&mut self, among: Filter) -> String {
        let one = self
            .noun(among, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!(
            "choose {one} you control, then each opponent chooses {one} they control with equal or \
             lesser power"
        )
    }

    /// That choice, and "if you chose a creature this way, exile each creature not chosen by any
    /// player this way".
    pub(in crate::render) fn no_stronger_kept(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::Joint(JointChoice::NoStrongerThanYours(among))),
            Effect::If {
                condition: Condition::Did,
                then:
                    &Effect::Exile(Objects::ExceptThose(&Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    })),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let kind = Kind::Permanent;
        let one = self.noun(among, kind).indefinite(kind);
        let each = self.noun(filter, kind).singular(kind);
        Some(vec![
            self.no_stronger(among),
            format!(
                "if you chose {one} this way, exile each {each} not chosen by any player this way"
            ),
        ])
    }
}

/// "A doom counter", "two +1/+1 counters".
fn counters(kind: CounterKind, count: u8) -> String {
    let counter = format!("{} counter", kind.name());
    counted(count, &counter, &format!("{counter}s"))
}
