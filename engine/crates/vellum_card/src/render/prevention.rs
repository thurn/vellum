//! How instructions deal, prevent, or replace damage: "prevent the next 4 damage that
//! would be dealt to any target this turn", "the next time a red source of your choice would
//! deal damage to you this turn, prevent that damage".

use super::Ctx;
use super::filters::Kind;
use super::words::number;
use crate::continuous::DamageMatch;
use crate::effect::{Amount, DividedTotal, Objects, Players, PreventSide, Prevention, Recipients};
use crate::filter::Filter;

impl Ctx {
    /// "This creature deals 3 damage to any target", or "deals 2 damage divided as you choose
    /// among one or two targets".
    pub(super) fn deal_damage(&mut self, to: Recipients, amount: Amount) -> Vec<String> {
        if let Amount::Divided { spec, total } = amount {
            let damage = match total {
                DividedTotal::Fixed(n) => format!("{n} damage"),
                DividedTotal::X => "X damage".to_owned(),
            };
            let recipients = self.divided_recipients(spec, total);
            return vec![format!(
                "{} deals {damage} divided as you choose among {recipients}",
                self.this_word()
            )];
        }
        if let Amount::Times(n, &Amount::Count(&Objects::Carried)) = amount
            && self.carries_exiled()
        {
            let to = self.recipients(to);
            return vec![format!(
                "{} deals {n} damage to {to} for each of those cards that are still exiled",
                self.this_word()
            )];
        }
        if let Amount::Count(objects) = amount
            && to == Recipients::Players(Players::DefendingPlayer)
        {
            let count = self.counted_objects(*objects).replacen(
                "defending player controls",
                "they control",
                1,
            );
            return vec![format!(
                "{} deals damage to defending player equal to the number of {count}",
                self.this_word()
            )];
        }
        let damage = if let Amount::Count(objects) = amount {
            format!(
                "damage equal to the number of {}",
                self.counted_objects(*objects)
            )
        } else {
            self.quantity(amount, "damage")
        };
        // "2 damage to target creature and 2 damage to that creature's controller".
        if let Recipients::Both(Players::ControllerOf(whose), objects @ Objects::Target(n)) = to
            && whose == objects
            && let Some(spec) = self.targets.get(n.index()).filter(|spec| !spec.several())
        {
            let noun = self.noun(super::conditions::kind_of(spec.filter), Kind::Permanent);
            return vec![format!(
                "{} deals {damage} to {} and {damage} to that {}'s controller",
                self.this_word(),
                self.objects(objects),
                noun.singular(Kind::Permanent)
            )];
        }
        let to = if let Recipients::Permanents(objects @ Objects::All { .. }) = to {
            self.each_of(objects)
        } else if to == Recipients::Permanents(Objects::This) {
            // The object deals the damage, so it is dealt to "itself", as Stuffy Doll's
            // "{T}: This creature deals 1 damage to itself."
            "itself".to_owned()
        } else {
            self.recipients(to)
        };
        vec![format!("{} deals {damage} to {to}", self.this_word())]
    }

    /// Who is dealt damage: "you", "target creature", "any target".
    pub(super) fn recipients(&mut self, to: Recipients) -> String {
        match to {
            Recipients::Players(players) => self.player(players),
            Recipients::Permanents(objects) => self.objects(objects),
            // "Any target": the one target, said once.
            Recipients::Both(Players::Target(a), Objects::Target(b)) if a == b => {
                self.objects(Objects::Target(b))
            }
            Recipients::Both(players, objects) => {
                format!("{} and {}", self.objects(objects), self.player(players))
            }
        }
    }

    /// The clause of an [`crate::Effect::PreventDamage`].
    pub(super) fn prevention(
        &mut self,
        to: Recipients,
        prevention: Prevention,
        from: Option<&'static Filter>,
        side: PreventSide,
        combat_only: bool,
    ) -> String {
        let subject = match (prevention, to) {
            (Prevention::All, Recipients::Permanents(Objects::Target(n)))
                if let Some(spec) = self.targets.get(n.index()).copied()
                    && !spec.several() =>
            {
                self.target(n)
                    .unwrap_or_else(|| self.noun(spec.filter, Kind::Permanent).that_permanent())
            }
            _ => self.recipients(to),
        };
        let damage = if combat_only {
            "combat damage"
        } else {
            "damage"
        };
        let dealt = match side {
            PreventSide::To => "dealt to",
            PreventSide::By => "dealt by",
            PreventSide::ToAndBy => "dealt to and dealt by",
        };
        let source = from.map(|filter| {
            let noun = self.noun(*filter, Kind::Source).indefinite(Kind::Source);
            format!("{noun} of your choice")
        });
        let event = match (side, source.as_deref()) {
            (PreventSide::To, Some(source)) => {
                format!("{source} would deal to {subject}")
            }
            (_, Some(source)) => format!("would be {dealt} {subject} from {source}"),
            (_, None) => format!("would be {dealt} {subject}"),
        };
        match prevention {
            Prevention::All => format!("prevent all {damage} that {event} this turn"),
            Prevention::Next(n) => format!("prevent the next {n} {damage} that {event} this turn"),
            Prevention::NextTime if side == PreventSide::To => {
                let source = source.as_deref().unwrap_or("a source");
                format!(
                    "the next time {source} would deal {damage} to {subject} this turn, prevent that \
                     damage"
                )
            }
            Prevention::NextTime => {
                format!("the next time {damage} {event} this turn, prevent that damage")
            }
        }
    }
}

impl Ctx {
    /// The clause of a static prevention of all damage to players
    /// ([`crate::Replaced::DamageTo`]): "prevent all damage that would be dealt to you".
    pub(super) fn prevented_to(&mut self, players: Players) -> String {
        format!(
            "prevent all damage that would be dealt to {}",
            self.player(players)
        )
    }
}

/// What a replacement of damage has a source deal instead.
#[derive(Clone, Copy)]
pub(super) enum Dealt {
    /// "That much damage plus N."
    Plus(u8),
    PlusAmount(Amount),
    /// "Double (triple, N times) that damage."
    Times(u8),
}

impl Ctx {
    /// The clause of a replacement that changes how much damage is dealt
    /// ([`crate::Replaced::Damage`]): "if a source would deal damage to a permanent or player,
    /// it deals double that damage to that permanent or player instead" (Furnace of Rath), "if
    /// a red source you control would deal damage to an opponent or a permanent an opponent
    /// controls, it deals that much damage plus 2 instead" (Torbran, Thane of Red Fell).
    pub(super) fn replaced_damage(&mut self, matching: DamageMatch, dealt: Dealt) -> String {
        let source = if matching.source == Filter::Any {
            "a source".to_owned()
        } else {
            self.noun(matching.source, Kind::Source)
                .indefinite(Kind::Source)
        };
        let damage = match matching.combat {
            None => "damage",
            Some(true) => "combat damage",
            Some(false) => "noncombat damage",
        };
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        let that = if matching.to.is_none() {
            " to that permanent or player"
        } else {
            ""
        };
        let dealt = match dealt {
            Dealt::PlusAmount(amount) => format!(
                "that much damage plus an amount of damage equal to {}",
                self.amount(amount)
            ),
            Dealt::Plus(n) => format!("that much damage plus {n}"),
            Dealt::Times(2) => "double that damage".to_owned(),
            Dealt::Times(3) => "triple that damage".to_owned(),
            Dealt::Times(n) => format!("{} times that damage", number(n)),
        };
        format!("if {source} would deal {damage} to {to}, it deals {dealt}{that} instead")
    }

    /// "All damage that would be dealt to you and other permanents you control is dealt to this
    /// creature instead" ([`crate::Rewrite::DealtTo`]).
    pub(super) fn redirected_damage(&mut self, matching: DamageMatch, instead: Objects) -> String {
        let whom = match matching.to {
            None => "players and permanents".to_owned(),
            Some(Recipients::Players(players)) => self.player(players),
            Some(Recipients::Permanents(objects)) => self.counted_objects(objects),
            Some(Recipients::Both(players, objects)) => {
                let permanents = self.counted_objects(objects);
                format!("{} and {permanents}", self.player(players))
            }
        };
        let source = if matching.source == Filter::Any {
            String::new()
        } else {
            let source = self.noun(matching.source, Kind::Source);
            format!(" by {}", source.plural(Kind::Source))
        };
        let damage = match matching.combat {
            None => "damage",
            Some(true) => "combat damage",
            Some(false) => "noncombat damage",
        };
        let instead = self.objects(instead);
        format!("all {damage} that would be dealt to {whom}{source} is dealt to {instead} instead")
    }

    /// One player or permanent of `to`, as a replacement of damage names who would be dealt
    /// it: "an opponent", "a creature you control", "an opponent or a permanent an opponent
    /// controls".
    fn one_recipient(&mut self, to: Recipients) -> String {
        let player = |players: Players| {
            if players == Players::You {
                "you"
            } else if players == Players::EachOpponent {
                "an opponent"
            } else {
                "a player"
            }
            .to_owned()
        };
        let mut permanent = |objects: Objects| {
            if let Objects::All { filter, .. } = objects {
                self.noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent)
            } else {
                "a permanent".to_owned()
            }
        };
        match to {
            Recipients::Players(players) => player(players),
            Recipients::Permanents(objects) => permanent(objects),
            Recipients::Both(players, objects) => {
                let permanents = permanent(objects);
                format!("{} or {permanents}", player(players))
            }
        }
    }
}
