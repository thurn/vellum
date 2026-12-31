//! "For each of those creatures, ...": one instruction carried out for each of some objects.

use super::super::filters::Kind;
use super::super::{Ctx, EachObject};
use super::prefix;
use crate::Behavior;
use crate::effect::{Effect, Objects, Players};
use crate::{CounterKind, Filter, Regeneration, SpecIx, TargetKind, Types, Zone};

impl Ctx {
    /// "You may move any number of +1/+1 counters from this creature onto other creatures"
    /// ([`CounterChoice::DistributeMovedCounters`](crate::CounterChoice::DistributeMovedCounters)).
    pub(in crate::render) fn distributes_moved(
        &mut self,
        from: Objects,
        to: Objects,
        kind: CounterKind,
    ) -> String {
        let from = self.objects(from);
        self.plural = false;
        let to = self.several(to, false);
        let kind = kind.name();
        format!("you may move any number of {kind} counters from {from} onto other {to}")
    }

    /// "Flip a coin for each creature that isn't a Demon, Devil, or Imp".
    pub(in crate::render) fn coin_for_each(&mut self, among: Objects) -> String {
        let each = self.several(among, false);
        let each = if let Objects::All { filter, .. } = among {
            let kind = Kind::Permanent;
            self.noun(filter, kind).singular(kind)
        } else {
            each
        };
        format!("flip a coin for each {each}")
    }

    /// "Each player flips a coin"
    /// ([`ChoiceEffect::FlipCoinEachPlayer`](crate::ChoiceEffect::FlipCoinEachPlayer)). What
    /// follows calls the tails players [`Players::Unpaid`].
    pub(in crate::render) fn coin_each_player(&mut self, players: Players) -> String {
        self.unpaid = Some("each player whose coin comes up tails".to_owned());
        self.clause(players, ("flip", "flips"), |_| "a coin".to_owned())
    }

    /// "Choose any number of target players or planeswalkers. For each of them, ..."
    /// ([`Effect::ForEachTarget`]).
    pub(in crate::render) fn for_each_target(
        &mut self,
        spec: SpecIx,
        effect: &Effect,
    ) -> Vec<String> {
        let choose = format!("choose {}", self.objects(Objects::Target(spec)));
        let mut clauses = self.effect(effect);
        prefix(&mut clauses, "for each of them, ");
        clauses.insert(0, choose);
        clauses
    }

    /// "For each of those cards, [effect]", where the effect names the card it is being done
    /// for as "the card" ([`Objects::Each`]). An effect unless you pay a cost is said as the
    /// choice it is, the cost first and then the effect, which CR 118.12a says means the same.
    pub(in crate::render) fn for_each_object(
        &mut self,
        objects: Objects,
        effect: &Effect,
    ) -> Vec<String> {
        if let Some(clause) = Self::attaches_equipment_put(objects, effect) {
            return vec![clause];
        }
        // One card exiled by the instruction before is named as such, with no "for each".
        if objects == Objects::Those && self.exiled_one {
            let saved = self.each.replace(EachObject {
                yours: self.those_yours,
                reference: super::super::EXILED_CARD,
            });
            let clauses = self.effect(effect);
            self.each = saved;
            return clauses;
        }
        // "Choose any number of target creatures you control. For each of them, create a token
        // that's a copy of that creature, ...": name the targets once before copying each.
        if let Objects::Target(n) = objects
            && self.mentioned.get(n.index()) != Some(&true)
            && (effect.is_faced_by_each_controller()
                || matches!(
                    effect,
                    Effect::CreateCopies {
                        of: Objects::Each,
                        ..
                    }
                ))
            && let Some(spec) = self.targets.get(n.index()).copied()
            && spec.kind == TargetKind::Permanent
            && spec.count > 1
        {
            let choose = format!("choose {}", self.objects(objects));
            let reference = if names_only_creatures(spec.filter) {
                "that creature"
            } else {
                "that permanent"
            };
            let saved = self.each.replace(EachObject {
                yours: false,
                reference,
            });
            let mut clauses = self.effect(effect);
            self.each = saved;
            prefix(&mut clauses, "for each of them, ");
            let mut out = vec![choose];
            out.extend(clauses);
            return out;
        }
        let exiled = self.exiled_targets_replaced(objects, effect);
        let (each, reference) = match exiled {
            Some(each) => (each, "it"),
            None => self.for_each_named(objects),
        };
        // "For each creature that dealt damage to this creature this turn, destroy that creature
        // unless its controller pays 2 life. A creature destroyed this way can't be regenerated."
        let destroyed = matches!(
            effect,
            Effect::Unless {
                effect: Effect::Destroy {
                    objects: Objects::Each,
                    regeneration: Regeneration::Forbidden,
                },
                player: Players::ControllerOf(Objects::Each),
                ..
            }
        );
        let reference = if destroyed {
            "that creature"
        } else {
            reference
        };
        // Cards revealed from your own library are "that card", put into your hand.
        let revealed = objects == Objects::Those && self.revealed_yours;
        let saved = self.each.replace(EachObject {
            yours: revealed || objects == Objects::Those && self.those_yours,
            reference: if revealed { "that card" } else { reference },
        });
        let mut clauses = if let Effect::Unless {
            effect,
            player: Players::You,
            cost,
        } = *effect
        {
            let pay = self.unless(Players::You, "you", cost);
            let pay = pay.strip_prefix("you ").unwrap_or(&pay).to_owned();
            let mut clauses = self.effect(effect);
            prefix(&mut clauses, &format!("{pay} or "));
            clauses
        } else if let Some(clause) = Self::owner_may_play(objects, effect) {
            vec![clause]
        } else {
            self.effect(effect)
        };
        self.each = saved;
        if destroyed && let Some(last) = clauses.last_mut() {
            "a creature destroyed this way can't be regenerated".clone_into(last);
            for clause in &mut clauses {
                *clause = clause.replacen("that creature's controller", "its controller", 1);
            }
        }
        prefix(&mut clauses, &format!("for each {each}, "));
        clauses
    }

    /// "For each creature exiled this way, its controller creates ...": the targets that the
    /// instruction before exiled, each replaced by a token of its controller's.
    fn exiled_targets_replaced(&mut self, objects: Objects, effect: &Effect) -> Option<String> {
        // "Exile all white creatures. For each creature exiled this way, its controller draws a
        // card."
        if objects == Objects::Those
            && let Effect::Draw {
                player: Players::ControllerOf(Objects::Each),
                ..
            } = effect
            && let Some(filter) = self.exiled_every
            && (names_only_creatures(filter)
                || matches!(filter, Filter::All(parts)
                    if parts.contains(&Filter::Types(Types::CREATURE))))
        {
            return Some("creature exiled this way".to_owned());
        }
        let (
            Objects::Those,
            &(Effect::CreateTokens {
                player: Players::ControllerOf(Objects::Each),
                ..
            }
            | Effect::RevealUntil {
                player: Players::ControllerOf(Objects::Each),
                ..
            }),
            [target],
        ) = (objects, effect, self.targets)
        else {
            return None;
        };
        // Revealing for each says "each creature exiled this way" only of targets split by
        // controller, as many as the caster likes.
        let split = matches!(effect, Effect::RevealUntil { .. }) && target.different.is_none();
        if self.done_this_way != Some("exiled") || split {
            return None;
        }
        let filter = target.filter;
        let kind = Kind::Permanent;
        let noun = self.noun(filter, kind).singular(kind);
        Some(format!("{noun} exiled this way"))
    }

    /// Whether an ability of this face exiles cards from the top of a library, so that "those" are cards
    /// "exiled this way".
    fn exiles_top_cards(&self) -> bool {
        self.face.is_some_and(|face| {
            face.abilities.iter().any(|ability| {
                matches!(ability.body(), Behavior::Data(effect)
                    if effect.any(&|one| matches!(one, Effect::Exile(Objects::LibraryTop { .. }))))
            })
        })
    }

    /// What "for each" says of `objects`, and what one of them is called after it.
    pub(in crate::render) fn for_each_named(&mut self, objects: Objects) -> (String, &'static str) {
        // Targets already named are "those creatures", and one of them is "it": "for each of
        // those creatures, create a Monster Role token attached to it".
        if let Some(named) = self.named_targets(objects) {
            (named, "it")
        } else if let Objects::All { zone, filter } = objects {
            (self.every_object(zone, filter, false), "it")
        } else if let Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: &whose @ Players::Target(_),
            filter,
        } = objects
        {
            // "For each tapped nonland permanent target opponent controls".
            let kind = Kind::Permanent;
            let each = self.noun(filter, kind).each_one(kind);
            (format!("{each} {} controls", self.player(whose)), "it")
        } else if objects == Objects::Those {
            ("of those cards".to_owned(), "the card")
        } else if let Objects::Matching(&Objects::Those, filter) = objects
            && self.exiles_top_cards()
        {
            // "For each nonland card exiled this way".
            let kind = Kind::Card(None);
            let one = self.noun(filter, kind).singular(kind);
            (format!("{one} exiled this way"), "it")
        } else {
            (format!("of {}", self.objects(objects)), "the card")
        }
    }

    /// "Of those creatures", of targets on the battlefield that an earlier instruction named.
    fn named_targets(&mut self, objects: Objects) -> Option<String> {
        let Objects::Target(n) = objects else {
            return None;
        };
        let spec = *self.targets.get(n.index())?;
        if spec.kind != TargetKind::Permanent || self.objects(objects) != "them" {
            return None;
        }
        // "Those permanents" already refers to the nonland group named above.
        let filter = if spec.filter == Filter::Not(&Filter::Types(Types::LAND)) {
            Filter::Any
        } else {
            spec.filter
        };
        let noun = self.noun(filter, Kind::Permanent);
        Some(format!("of those {}", noun.plural(Kind::Permanent)))
    }
}

/// Whether `filter` is "creature", "creature you control" or "creature you don't control".
pub(in crate::render) fn names_only_creatures(filter: Filter) -> bool {
    matches!(
        filter,
        Filter::Types(Types::CREATURE)
            | Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You) | Filter::Not(&Filter::Whose(&Players::You)),
            ])
    )
}
