//! What a shield does right after it prevents damage: "if damage is prevented this way, you may
//! have this deal that much damage to target creature".

use super::super::words;
use super::{Amount, Ctx, Filter, Kind, Objects, PreventSide, Prevention, Recipients};
use crate::effect::Follow;
use crate::index::AbilityIx;

impl Ctx {
    /// What an [`crate::DamageInstruction::PreventDamage`] says after what it prevents, if anything.
    pub(in crate::render) fn after_preventing(
        &mut self,
        prevention: Prevention,
        then: Option<AbilityIx>,
    ) -> Vec<String> {
        if prevention == Prevention::NextTimeDealtBack {
            return vec![format!(
                "if damage is prevented this way, {} deals that much damage to that source's \
                 controller",
                self.this_word()
            )];
        }
        if let Prevention::NextTimeDealtBackIf(source) = prevention {
            let source = self.noun(*source, Kind::Source).indefinite(Kind::Source);
            return vec![format!(
                "if damage from {source} is prevented this way, {} deals that much damage to the \
                 source's controller",
                self.this_word()
            )];
        }
        match prevention {
            Prevention::AllThen(Follow::GainLife) | Prevention::NextAndGainLife(_) => {
                return vec!["you gain life equal to the damage prevented this way".to_owned()];
            }
            Prevention::AllThen(Follow::Counters(kind)) => {
                let counter = words::with_article(&format!("{} counter", kind.name()));
                return vec![format!(
                    "for each 1 damage prevented this way, put {counter} on that creature"
                )];
            }
            Prevention::AllThen(Follow::GainLifeFromColors(colors)) => {
                let source = self
                    .noun(crate::Filter::Colors(colors), Kind::Source)
                    .indefinite(Kind::Source);
                return vec![format!(
                    "whenever damage from {source} is prevented this way this turn, you gain that \
                     much life"
                )];
            }
            Prevention::NextTimeThen(Follow::GainLifeFromColors(colors)) => {
                let source = self
                    .noun(crate::Filter::Colors(colors), Kind::Source)
                    .indefinite(Kind::Source);
                return vec![format!(
                    "if damage from {source} is prevented this way, you gain that much life"
                )];
            }
            Prevention::AllThen(Follow::CountersOfDamage(_)) => {
                return Vec::new();
            }
            _ => {}
        }
        if prevention == Prevention::All
            && let Some(ability) = then
            && let Some(rider) = self
                .face
                .and_then(|face| face.abilities.get(ability.index()))
                .filter(|rider| rider.replacement() == Some(&crate::Replacement::IF_PREVENTED))
            && let crate::Behavior::Data(crate::Effect::CreateTokens {
                player: crate::Players::You,
                token,
                count: Amount::Carried,
                arrival,
            }) = rider.body()
            && *arrival == crate::effect::Arrival::NONE
        {
            let created = self.tokens(token, Amount::Fixed(1));
            return vec![format!(
                "for each 1 damage prevented this way, create {created}"
            )];
        }
        then.map_or_else(Vec::new, |then| self.when_prevented(then))
    }

    /// The clause of an [`crate::DamageInstruction::PreventDamage`] but for what follows it. "Prevent all damage
    /// that would be dealt by creatures this turn" names a group with the turn after it, where the
    /// life gained is for that damage ([`Prevention::AllThen`]).
    pub(in crate::render) fn prevented_before(
        &mut self,
        to: Recipients,
        prevention: Prevention,
        from: Option<&'static Filter>,
        side: PreventSide,
        combat_only: bool,
    ) -> String {
        let Prevention::AllThen(follow) = prevention else {
            return self.prevention(to, prevention, from, side, combat_only);
        };
        if let Follow::CountersOfDamage(kind) = follow {
            let what = match to {
                Recipients::Permanents(objects) => self.objects(objects),
                _ => "it".to_owned(),
            };
            let damage = super::damage_kind(combat_only.then_some(true));
            return format!(
                "if {damage} would be dealt to {what} this turn, prevent that damage and put \
                 that many {} counters on it",
                kind.name()
            );
        }
        if let (Recipients::Permanents(Objects::All { filter, .. }), PreventSide::By) = (to, side) {
            let dealers = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
            let damage = super::damage_kind(combat_only.then_some(true));
            return format!("prevent all {damage} that would be dealt by {dealers} this turn");
        }
        self.prevention(to, Prevention::All, from, side, combat_only)
    }

    /// What [`crate::KeywordEffect::ReflectPrevented`] says.
    pub(in crate::render) fn reflects_prevented(&mut self) -> Vec<String> {
        let this = self.this_word();
        vec![
            format!(
                "if damage from a creature source is prevented this way, {this} deals that much \
                 damage to that creature"
            ),
            format!(
                "if damage from a noncreature source is prevented this way, {this} deals that much \
                 damage to the source's controller"
            ),
        ]
    }

    /// "When damage is prevented this way, this deals that much damage to that source's
    /// controller", after a shield whose `then` is `ability`.
    pub(in crate::render) fn when_prevented(&mut self, ability: AbilityIx) -> Vec<String> {
        // "If damage is prevented this way, create that many ... tokens".
        let rider = self
            .face
            .and_then(|face| face.abilities.get(ability.index()))
            .filter(|rider| rider.replacement() == Some(&crate::Replacement::IF_PREVENTED));
        if let Some(rider) = rider {
            if matches!(
                rider.body(),
                crate::Behavior::Data(crate::Effect::May {
                    effect: crate::Effect::DealDamage {
                        to: Recipients::Permanents(Objects::Carried),
                        amount: Amount::Carried
                    },
                    ..
                })
            ) {
                let target = self
                    .target(crate::SpecIx::new(0))
                    .unwrap_or_else(|| "target creature".to_owned());
                return vec![format!(
                    "if damage is prevented this way, you may have {} deal that much damage to {target}",
                    self.this_word()
                )];
            }
            if let crate::Behavior::Data(crate::Effect::GainLife {
                player: crate::Players::You,
                amount: Amount::Carried,
            }) = rider.body()
            {
                return vec!["you gain life equal to the damage prevented this way".to_owned()];
            }
            if let crate::Behavior::Data(crate::Effect::Exile(Objects::LibraryTop {
                players: crate::Players::You,
                count: Amount::Carried,
            })) = rider.body()
            {
                return vec![
                    "exile cards from the top of your library equal to the damage prevented this way"
                        .to_owned(),
                ];
            }
            if let crate::Behavior::Data(crate::Effect::AddCounters {
                objects: Objects::Carried,
                kind,
                count: Amount::Carried,
            }) = rider.body()
            {
                let counter = words::with_article(&format!("{} counter", kind.name()));
                return vec![format!(
                    "for each 1 damage prevented this way, put {counter} on that creature"
                )];
            }
            if let crate::Behavior::Data(crate::Effect::Delay {
                ability,
                carrying: Some(Amount::Carried),
                object: Some(Objects::Carried),
                ..
            }) = rider.body()
                && let Some(crate::Behavior::Data(crate::Effect::AddCounters { kind, .. })) = self
                    .face
                    .and_then(|face| face.abilities.get(ability.index()))
                    .map(crate::Ability::body)
            {
                let counter = words::with_article(&format!("{} counter", kind.name()));
                // A target that can only be a creature needs no "if it's a creature".
                let creature = matches!(
                    self.targets,
                    [spec] if spec.kind == crate::TargetKind::Permanent
                        && crate::render::clauses::for_each::names_only_creatures(spec.filter)
                );
                let (condition, it) = if creature {
                    ("", "that creature")
                } else {
                    ("if it's a creature, ", "it")
                };
                return vec![format!(
                    "{condition}put {counter} on {it} for each 1 damage prevented this way at the \
                     beginning of the next end step"
                )];
            }
            if let crate::Behavior::Data(crate::Effect::Keyword(
                crate::KeywordEffect::ReflectPrevented,
            )) = rider.body()
            {
                return self.reflects_prevented();
            }
            let mut clauses = self.body(rider.body());
            let this = self.this_word();
            if let Some(first) = clauses.first_mut() {
                // A card's own name keeps its capital: "[this spell] deals that much damage".
                let said = if first.starts_with(&this) {
                    first.clone()
                } else {
                    words::uncapitalized(first)
                };
                *first = format!("if damage is prevented this way, {said}");
            }
            return clauses;
        }
        let saved = self.that_player.replace("that source's controller");
        let clauses = self.reflexive_led("damage is prevented this way", ability, false);
        self.that_player = saved;
        clauses
    }
}
