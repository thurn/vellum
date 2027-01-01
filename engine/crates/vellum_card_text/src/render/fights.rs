//! Two creatures chosen in a sentence of their own, because what comes between is done to one
//! of them only under a condition: "Choose target creature you control and target creature you
//! don't control. Put a +1/+1 counter on the creature you control if the gift was promised.
//! Then those creatures fight each other.", or "... If there are four or more card types among
//! cards in your graveyard, put two +1/+1 counters on the creature you control. The creature
//! you control deals damage equal to its power to the creature an opponent controls."

use super::Ctx;
use super::words::number;
use crate::OwnRecipient;
use crate::Stat;
use crate::effect::{Amount, Condition, Effect, Objects, Recipients};
use crate::index::SpecIx;
use vellum_card::DamageInstruction;

impl Ctx {
    /// Records the second of two target creatures that fight ([`Ctx::fought`]), and returns
    /// whether an earlier "choose" named it.
    pub(super) fn note_fought(&mut self, first: Objects, second: Objects) -> bool {
        if let (Objects::Target(_), Objects::Target(n)) = (first, second) {
            self.fought = Some(n);
        }
        matches!(second, Objects::Target(n) if self.mentioned.get(n.index()) == Some(&true))
    }

    /// "The player or planeswalker it's attacking", of the creature `attacker` names.
    pub(super) fn attacked_by(&mut self, attacker: Objects) -> String {
        let attacker = self.objects(attacker);
        if attacker == "it" {
            "the player or planeswalker it's attacking".to_owned()
        } else {
            format!("the player or planeswalker {attacker} is attacking")
        }
    }

    /// "Target player or planeswalker and each creature that player or that planeswalker's
    /// controller controls" ([`crate::Recipients::TargetAndCreatures`]).
    pub(super) fn target_and_creatures(&mut self, spec: crate::SpecIx) -> String {
        format!(
            "{} and each creature that player or that planeswalker's controller controls",
            self.objects(Objects::Target(spec))
        )
    }

    /// Renders [`DamageInstruction::DealDamageSplit`] or [`DamageInstruction::DamageTargetAndCreatures`].
    pub(super) fn any_split(&mut self, effect: &Effect) -> Vec<String> {
        if let Effect::Damage(DamageInstruction::DealDamageSplit { from, parts }) = *effect {
            self.split_damage(from, parts)
        } else if let Effect::Damage(DamageInstruction::DamageTargetAndCreatures {
            index,
            primary,
            others,
        }) = *effect
        {
            vec![self.damage_target_and_creatures(index, primary, others)]
        } else {
            unreachable!("only split damage effects call any_split_damage")
        }
    }

    /// "This deals 4 damage to target player or planeswalker and 1 damage to each creature that
    /// player or that planeswalker's controller controls"
    /// ([`DamageInstruction::DamageTargetAndCreatures`]).
    pub(super) fn damage_target_and_creatures(
        &mut self,
        index: crate::SpecIx,
        primary: u8,
        others: u8,
    ) -> String {
        self.dealt_damage_this_way = true;
        let source = self.this_word();
        let target = self.objects(Objects::Target(index));
        let primary = self.quantity(crate::Amount::Fixed(primary), "damage");
        let others = self.quantity(crate::Amount::Fixed(others), "damage");
        format!(
            "{source} deals {primary} to {target} and {others} to each creature that player or \
             that planeswalker's controller controls"
        )
    }

    /// "Each creature deals damage to itself equal to its power"
    /// ([`DamageInstruction::DealDamageToThemselves`]).
    pub(super) fn damage_to_themselves(&mut self, objects: Objects) -> String {
        let each = self.each_of(objects);
        format!("{each} deals damage to itself equal to its power")
    }

    /// "Each enchantment deals 2 damage to its controller" ([`DamageInstruction::DealDamageByEach`]).
    pub(super) fn damage_by_each(&mut self, from: Objects, to: OwnRecipient, amount: u8) -> String {
        let each = self.each_of(from);
        let to = match to {
            OwnRecipient::Controller => "its controller",
            OwnRecipient::Host => "the creature it's attached to",
        };
        format!("{each} deals {amount} damage to {to}")
    }

    /// "[First] fights [second]", or the two dealing damage to each other without fighting.
    pub(super) fn fights(&mut self, effect: &Effect) -> Vec<String> {
        if let Effect::MutualDamage {
            first,
            second,
            stat,
        } = *effect
        {
            return vec![self.mutual_damage(first, second, stat)];
        }
        let Effect::Fight(first, second) = *effect else {
            return Vec::new();
        };
        // The two targets of one "target": "Choose two target creatures that share no creature
        // types. Those creatures fight each other."
        if first == second
            && matches!(first, Objects::Target(n)
                if self.targets.get(n.index()).is_some_and(|spec| spec.several()))
        {
            return vec![
                format!("choose {}", self.objects(first)),
                "those creatures fight each other".to_owned(),
            ];
        }
        // A target "choose" named is "that creature"; "may have" precedes the verb.
        let named = self.note_fought(first, second);
        let second = if named {
            "that creature".to_owned()
        } else {
            self.objects(second)
        };
        let verb = if self.may { "fight" } else { "fights" };
        vec![format!("{} {verb} {second}", self.objects(first))]
    }

    /// "Choose [first] and [second]. Each of those creatures deals damage equal to its [stat]
    /// to the other."
    fn mutual_damage(&mut self, first: Objects, second: Objects, stat: Stat) -> String {
        let first = self.objects(first);
        let second = self.objects(second);
        let stat = stat.name();
        format!(
            "choose {first} and {second}. Each of those creatures deals damage equal to its \
             {stat} to the other"
        )
    }

    /// The clauses of such a fight, or of such a bite ([CR 701.14a](https://yawgatog.com/resources/magic-rules/#R70114a):
    /// "A spell or ability may instruct a creature to fight another creature").
    pub(super) fn fight_named_before(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        if let [
            Effect::Tap(Objects::Target(first)),
            Effect::Tap(Objects::Target(second)),
            Effect::Fight(Objects::Target(f1), Objects::Target(f2)),
        ] = *effects
            && first == f1
            && second == f2
            && !self.mentioned.contains(&true)
        {
            let one = self.target(first)?;
            let other = self.target(second)?;
            return Some(vec![
                format!("tap {one} and {other}"),
                "those creatures fight each other".to_owned(),
            ]);
        }
        // The gift is given before the other effects, and its keyword line says it (CR 702.174j).
        let effects = match effects {
            [gift, rest @ ..] if gift.promised_gift().is_some() => rest,
            other => other,
        };
        let [
            Effect::If {
                condition,
                then:
                    &Effect::AddCounters {
                        objects: Objects::Target(countered),
                        kind,
                        count: Amount::Fixed(count),
                    },
                otherwise: None,
            },
            last,
        ] = *effects
        else {
            return None;
        };
        let paid = matches!(condition, Condition::Paid(_));
        let entered =
            matches!(condition, Condition::EnteredThisTurn(Objects::Target(of)) if of == countered);
        let (first, second, fights) =
            if let Effect::Fight(Objects::Target(first), Objects::Target(second)) = last
                && (paid || entered)
                && count == 1
            {
                (first, second, true)
            } else if let Effect::Damage(DamageInstruction::DealDamageFrom {
                from: Objects::Target(first),
                to: &Recipients::Permanents(Objects::Target(second)),
                amount: Amount::Power(Objects::Target(power)),
            }) = last
                && !paid
                && !entered
                && power == first
            {
                (first, second, false)
            } else {
                return None;
            };
        if countered != first || first != SpecIx::new(0) || self.mentioned.contains(&true) {
            return None;
        }
        let mentioned = self.mentioned.clone();
        let one = self.target(first)?;
        let other = self.target(second)?;
        let condition = self.condition(condition);
        let choose = format!("choose {one} and {other}");
        if fights {
            let counter = format!("put a {} counter on", kind.name());
            return Some(vec![
                choose,
                if entered {
                    format!("if the creature you control entered this turn, {counter} it")
                } else {
                    format!("{counter} the creature you control if {condition}")
                },
                "then those creatures fight each other".to_owned(),
            ]);
        }
        // "Up to one target creature" is not "the creature": leave such a pair to the general
        // wording, which has yet to name its targets.
        let (Some(one), Some(other)) = (one.strip_prefix("target "), other.strip_prefix("target "))
        else {
            self.mentioned = mentioned;
            return None;
        };
        let (one, other) = (format!("the {one}"), format!("the {other}"));
        let counters = if count == 1 {
            format!("a {} counter", kind.name())
        } else {
            format!("{} {} counters", number(count), kind.name())
        };
        Some(vec![
            choose,
            format!("if {condition}, put {counters} on {one}"),
            format!("{one} deals damage equal to its power to {other}"),
        ])
    }
}
