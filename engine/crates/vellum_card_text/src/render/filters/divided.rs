//! The recipients a total of damage is divided among: "divided as you choose among one or two
//! targets", "any number of target creatures".

use super::Kind;
use crate::effect::DividedTotal;
use crate::filter::Filter;
use crate::render::Ctx;
use crate::render::words::{list, number};
use crate::target::{TargetKind, TargetSpec};

impl Ctx {
    /// "[This] deals X damage divided as you choose among [recipients]", and where X is doubled
    /// from a number, "If X is 6 or more, [this] deals twice X damage divided as you choose
    /// among them instead."
    pub(in crate::render) fn divided_damage(
        &mut self,
        spec: crate::SpecIx,
        total: DividedTotal,
    ) -> String {
        if let DividedTotal::Of(&crate::Amount::If {
            condition,
            then,
            otherwise,
        }) = total
        {
            let recipients = self.divided_recipients(spec, total);
            let this = self.this_word();
            let first = match otherwise {
                &crate::Amount::X => "X damage".to_owned(),
                _ => format!("{} damage", self.amount(*otherwise)),
            };
            let condition = self.condition(*condition);
            let then = self.amount(*then);
            let instead = match (otherwise, self.targets.get(spec.index())) {
                (&crate::Amount::X, _) => "them",
                (_, Some(target)) if target.kind == TargetKind::PermanentOrPlayer => {
                    "those permanents and/or players"
                }
                _ => "them",
            };
            return format!(
                "{this} deals {first} divided as you choose among {recipients}. If {condition}, {} deals {then} damage divided as you choose among {instead} instead",
                self.this_word()
            );
        }
        // Its own power needs no X: "deals damage equal to its power divided as you choose".
        let damage = match total {
            // Targets counted by the same amount are "up to X", and the total is X.
            DividedTotal::Of(&crate::Amount::Power(crate::Objects::This))
                if (self.targets.get(spec.index()))
                    .is_none_or(|spec| spec.up_to_amount.is_none()) =>
            {
                "damage equal to its power".to_owned()
            }
            DividedTotal::Of(&crate::Amount::ManaValue(crate::Objects::Paid(
                crate::CostAction::Unattach,
            ))) => format!(
                "damage equal to {}'s mana value",
                self.paid_noun(crate::CostAction::Unattach)
            ),
            DividedTotal::Fixed(n) => format!("{n} damage"),
            // The spell's own X plus a number is said outright, as Meteor Shower does.
            DividedTotal::Of(&crate::Amount::Plus(n, &crate::Amount::X)) => {
                format!("X plus {n} damage")
            }
            DividedTotal::X | DividedTotal::Carried => "X damage".to_owned(),
            DividedTotal::Of(amount) | DividedTotal::UpTo(amount) => {
                self.announce_x(*amount);
                "X damage".to_owned()
            }
        };
        let recipients = self.divided_recipients(spec, total);
        format!(
            "{} deals {damage} divided as you choose among {recipients}",
            self.this_word()
        )
    }

    /// The recipients after "divided as you choose among" or "distribute ... among".
    pub(in crate::render) fn divided_recipients(
        &mut self,
        index: crate::SpecIx,
        total: DividedTotal,
    ) -> String {
        let Some(&spec) = self.targets.get(index.index()) else {
            return "targets".to_owned();
        };
        if let Some(mentioned) = self.mentioned.get_mut(index.index()) {
            *mentioned = true;
        }
        let total = match total {
            DividedTotal::Fixed(n) => n,
            DividedTotal::X
            | DividedTotal::Carried
            | DividedTotal::Of(_)
            | DividedTotal::UpTo(_) => u8::MAX,
        };
        self.divided_recipients_spec(spec, total, true)
    }

    /// Notes that the ability calls the total it divides X, and that X is `amount` as the division
    /// is announced: "where X is the number of creature cards in your graveyard as you cast this
    /// spell".
    pub(in crate::render) fn announce_x(&mut self, amount: crate::Amount) {
        // The greatest damage "this turn" says its own time.
        let says_when = matches!(amount, crate::Amount::GreatestDamageThisTurn);
        let when = match self.ability.map(|ability| ability.kind()) {
            _ if says_when => "",
            Some(crate::AbilityKind::Spell) => " as you cast this spell",
            Some(crate::AbilityKind::Activated) => " as you activate this ability",
            _ => "",
        };
        self.x_is = Some(format!("{}{when}", self.amount(amount)));
    }

    /// "Distribute two +1/+1 counters among one or two target creatures".
    pub(in crate::render) fn distribute_counters(
        &mut self,
        kind: crate::CounterKind,
        spec: crate::SpecIx,
        total: DividedTotal,
    ) -> Vec<String> {
        let name = kind.name();
        let amount = match total {
            DividedTotal::Fixed(n) => crate::Amount::Fixed(n),
            // The carried number is the X the payment before it named.
            DividedTotal::X | DividedTotal::Carried => crate::Amount::X,
            DividedTotal::Of(amount) => {
                // The spell's own X needs no definition.
                if *amount != crate::Amount::X {
                    self.announce_x(*amount);
                }
                crate::Amount::X
            }
            // "Up to that many" after "if you gained life this turn".
            DividedTotal::UpTo(amount) => {
                if !matches!(
                    amount,
                    crate::Amount::Tally(_, crate::Tally::LifeGained, crate::Span::ThisTurn)
                ) {
                    self.announce_x(*amount);
                }
                crate::Amount::X
            }
        };
        let counters = match total {
            DividedTotal::UpTo(crate::Amount::Tally(
                _,
                crate::Tally::LifeGained,
                crate::Span::ThisTurn,
            )) => format!("up to that many {name} counters"),
            DividedTotal::UpTo(_) => format!("up to X {name} counters"),
            DividedTotal::Fixed(_)
            | DividedTotal::X
            | DividedTotal::Carried
            | DividedTotal::Of(_) => self.count_of(
                amount,
                &format!("{name} counter"),
                &format!("{name} counters"),
            ),
        };
        let recipients = self.divided_recipients(spec, total);
        let rest = format!("{counters} among {recipients}");
        vec![
            self.clause(crate::Players::You, ("distribute", "distributes"), |_| {
                rest.clone()
            }),
        ]
    }

    /// "Distribute three stun counters among any number of tapped creatures your opponents
    /// control".
    pub(in crate::render) fn distribute_among(
        &mut self,
        objects: crate::Objects,
        kind: crate::CounterKind,
        count: crate::Amount,
        some: bool,
    ) -> Vec<String> {
        let name = kind.name();
        // A required choice among few counters says how many objects may share them.
        let number = match count {
            crate::Amount::Fixed(2) if some => "one or two",
            crate::Amount::Fixed(3) if some => "one, two, or three",
            _ => "any number of",
        };
        let counters = self.count_of(
            count,
            &format!("{name} counter"),
            &format!("{name} counters"),
        );
        // "Among it and any number of commanders": the source is one of the recipients
        // whether or not it is chosen with the others.
        let rest = if let crate::Objects::All {
            zone: crate::Zone::Battlefield,
            filter: Filter::AnyOf([source, others]),
        } = objects
            && *source == Filter::OneOf(&crate::Objects::This)
        {
            let others = self.noun(*others, Kind::Permanent).plural(Kind::Permanent);
            format!("{counters} among it and any number of {others}")
        } else {
            let among = self.objects(objects);
            let among = among.strip_prefix("all ").unwrap_or(&among);
            format!("{counters} among {number} {among}")
        };
        vec![
            self.clause(crate::Players::You, ("distribute", "distributes"), |_| {
                rest.clone()
            }),
        ]
    }

    /// "Move a +1/+1 counter from this creature onto that creature".
    pub(in crate::render) fn move_counter(
        &mut self,
        kind: Option<crate::CounterKind>,
        from: crate::Objects,
        to: crate::Objects,
    ) -> Vec<String> {
        let article = kind.map_or_else(
            || "a".to_owned(),
            |kind| crate::render::words::with_article(kind.name()),
        );
        let rest = format!(
            "{article} counter from {} onto {}",
            self.objects(from),
            self.objects(to)
        );
        vec![self.clause(crate::Players::You, ("move", "moves"), |_| rest.clone())]
    }

    /// "Move a counter of each kind not on this creature from another target permanent you control
    /// onto this creature".
    pub(in crate::render) fn move_one_of_each_missing_counter(
        &mut self,
        from: crate::Objects,
        to: crate::Objects,
    ) -> Vec<String> {
        let rest = format!(
            "a counter of each kind not on {} from {} onto {}",
            self.objects(to),
            self.objects(from),
            self.objects(to)
        );
        vec![self.clause(crate::Players::You, ("move", "moves"), |_| rest.clone())]
    }

    /// "Move one or more counters from this creature onto another target permanent you control".
    pub(in crate::render) fn move_some_counters(
        &mut self,
        from: crate::Objects,
        to: crate::Objects,
    ) -> Vec<String> {
        let rest = format!(
            "one or more counters from {} onto {}",
            self.objects(from),
            self.objects(to)
        );
        vec![self.clause(crate::Players::You, ("move", "moves"), |_| rest.clone())]
    }

    /// "Move all counters from target creature onto another target creature".
    pub(in crate::render) fn move_all_counters(
        &mut self,
        from: crate::Objects,
        to: crate::Objects,
    ) -> Vec<String> {
        let rest = format!(
            "all counters from {} onto {}",
            self.objects(from),
            self.objects(to)
        );
        vec![self.clause(crate::Players::You, ("move", "moves"), |_| rest.clone())]
    }

    /// "Move all +1/+1 counters from target land you control onto target creature".
    pub(in crate::render) fn move_all_counters_of_kind(
        &mut self,
        from: crate::Objects,
        to: crate::Objects,
        kind: crate::CounterKind,
    ) -> Vec<String> {
        let rest = format!(
            "all {} counters from {} onto {}",
            kind.name(),
            self.objects(from),
            self.objects(to)
        );
        vec![self.clause(crate::Players::You, ("move", "moves"), |_| rest.clone())]
    }

    /// "Move X +1/+1 counters from this creature onto another target creature".
    pub(in crate::render) fn move_counters(
        &mut self,
        from: crate::Objects,
        to: crate::Objects,
        kind: crate::CounterKind,
        count: crate::Amount,
    ) -> Vec<String> {
        let counter = format!("{} counter", kind.name());
        let counters = self.count_of(count, &counter, &format!("{counter}s"));
        let rest = format!(
            "{counters} from {} onto {}",
            self.objects(from),
            self.objects(to)
        );
        vec![self.clause(crate::Players::You, ("move", "moves"), |_| rest.clone())]
    }

    /// "If that creature has haste and this creature doesn't, put a haste counter on this
    /// creature. Do the same for flying, first strike, and vigilance."
    pub(in crate::render) fn copy_keyword_counters(
        &mut self,
        from: crate::Objects,
        to: crate::Objects,
        keywords: crate::Keywords,
    ) -> Vec<String> {
        let kinds: Vec<&str> = crate::KeywordEffect::copied_counters(keywords)
            .map(crate::CounterKind::name)
            .collect();
        let Some((first, rest)) = kinds.split_first() else {
            return Vec::new();
        };
        let from = self.objects(from);
        let onto = self.objects(to);
        let mut text =
            format!("if {from} has {first} and {onto} doesn't, put a {first} counter on {onto}");
        match rest {
            [] => {}
            [only] => text = format!("{text}. Do the same for {only}"),
            [most @ .., last] => {
                text = format!("{text}. Do the same for {}, and {last}", most.join(", "));
            }
        }
        vec![text]
    }

    /// "Put its counters on target creature you control".
    pub(in crate::render) fn put_counters_of(
        &mut self,
        from: crate::Objects,
        to: crate::Objects,
    ) -> Vec<String> {
        // The object an ability has just spoken of, its own or the one it triggered on, is "it".
        let whose = if matches!(from, crate::Objects::This | crate::Objects::TriggeredOn) {
            "its".to_owned()
        } else {
            format!("{}'s", self.objects(from))
        };
        let rest = format!("{whose} counters on {}", self.objects(to));
        vec![self.clause(crate::Players::You, ("put", "puts"), |_| rest.clone())]
    }

    /// "Put one of each of those kinds of counters on up to one other target creature".
    pub(in crate::render) fn put_triggered_kinds(&mut self, to: crate::Objects) -> Vec<String> {
        let rest = format!(
            "one of each of those kinds of counters on {}",
            self.objects(to)
        );
        vec![self.clause(crate::Players::You, ("put", "puts"), |_| rest.clone())]
    }

    /// "Put the same number and kind of counters on this creature".
    pub(in crate::render) fn put_triggered_counters(&mut self, to: crate::Objects) -> Vec<String> {
        let rest = format!(
            "the same number and kind of counters on {}",
            self.objects(to)
        );
        vec![self.clause(crate::Players::You, ("put", "puts"), |_| rest.clone())]
    }

    /// "Remove all counters from it".
    pub(in crate::render) fn remove_all_counters(
        &mut self,
        objects: crate::Objects,
    ) -> Vec<String> {
        let from = format!("all counters from {}", self.objects(objects));
        vec![self.clause(crate::Players::You, ("remove", "removes"), |_| from.clone())]
    }

    /// "Double the number of +1/+1 counters on each creature you control", or with no kind
    /// "double the number of each kind of counter on each creature you control".
    pub(in crate::render) fn double_counters(
        &mut self,
        objects: crate::Objects,
        kind: Option<crate::CounterKind>,
    ) -> Vec<String> {
        // "Each of those creatures": the targets an instruction before named.
        let said = if let crate::Objects::Target(n) = objects
            && self.target_is_plural(n)
            && self.mentioned.get(n.index()) == Some(&true)
        {
            self.targets.get(n.index()).copied()
        } else {
            None
        };
        let target = if let Some(spec) = said {
            let kind = crate::render::conditions::kind_of(spec.filter);
            let noun = self.noun(kind, Kind::Permanent);
            format!("each of those {}", noun.plural(Kind::Permanent))
        } else {
            self.each_of(objects)
        };
        let on = match kind {
            Some(kind) => format!("the number of {} counters on {target}", kind.name()),
            None => format!("the number of each kind of counter on {target}"),
        };
        vec![self.clause(crate::Players::You, ("double", "doubles"), |_| on.clone())]
    }

    /// "Double the number of each kind of counter you have", or with a kind "double the number
    /// of [kind] counters [player] has".
    pub(in crate::render) fn double_player_counters(
        &mut self,
        player: crate::Players,
        kind: Option<crate::CounterKind>,
    ) -> Vec<String> {
        let who = self.player(player);
        let verb = if player == crate::Players::You {
            "have"
        } else {
            "has"
        };
        let on = match kind {
            Some(kind) => format!("the number of {} counters {who} {verb}", kind.name()),
            None => format!("the number of each kind of counter {who} {verb}"),
        };
        vec![self.clause(crate::Players::You, ("double", "doubles"), |_| on.clone())]
    }

    pub(in crate::render) fn divided_recipients_spec(
        &mut self,
        spec: TargetSpec,
        total: u8,
        with_target: bool,
    ) -> String {
        let limit = target_limit(spec, total, with_target);
        if spec.kind == TargetKind::PermanentOrPlayer {
            return match (
                spec.required() == 0,
                if spec.required() == 1 && !spec.exactly_x && !spec.up_to_x {
                    total.min(spec.count)
                } else {
                    total
                },
            ) {
                (true, 1) => "up to one target".to_owned(),
                (false, 1) => "one target".to_owned(),
                (false, 2) => "one or two targets".to_owned(),
                (false, 3) if spec.required() == 1 && spec.count == 3 => {
                    "one, two, or three targets".to_owned()
                }
                _ => match limit {
                    Some(limit) => format!("up to {limit} targets"),
                    None => "any number of targets".to_owned(),
                },
            };
        }
        let target_word = if with_target { "target " } else { "" };
        let kind = if spec.kind == TargetKind::Player {
            Kind::Player
        } else if spec.kind == TargetKind::GraveyardCard {
            Kind::Card(Some(crate::Zone::Graveyard))
        } else {
            Kind::Permanent
        };
        let mut noun = self.noun(spec.filter, kind);
        self.together(&mut noun, spec);
        let other = if spec.other || spec.distinct {
            "other "
        } else {
            ""
        };
        if total == 1 {
            let count = if spec.required() == 0 {
                "up to one"
            } else {
                "one"
            };
            return format!("{count} {other}{target_word}{}", noun.singular(kind));
        }
        // "Two target creatures": a spec that takes exactly so many, of which `total` are left, or
        // one of each player's.
        if !spec.optional && (spec.count > 1 || spec.one_each()) {
            let count = number(total);
            return format!("{count} {other}{target_word}{}", noun.plural(kind));
        }
        let count = if spec.up_to_amount.is_some() {
            "up to X".to_owned()
        } else if spec.exactly_x {
            "X".to_owned()
        } else if let Some(limit) = limit {
            format!("up to {limit}")
        } else if total >= 3 && spec.required() == 1 && spec.count == 3 && !spec.up_to_x {
            "one, two, or three".to_owned()
        } else if total > 2 && spec.required() == 1 && spec.count == 2 && !spec.up_to_x {
            "one or two".to_owned()
        } else if spec.required() == 0 || total > 2 {
            "any number of".to_owned()
        } else {
            "one or two".to_owned()
        };
        let names = if let Filter::AnyOf(filters) = spec.filter {
            let mut nouns: Vec<_> = filters.iter().map(|&f| self.noun(f, kind)).collect();
            // "Creatures and/or planeswalkers your opponents control": a controller that
            // every alternative has is said once.
            let shared = nouns
                .first()
                .and_then(|noun| noun.suffixes.last())
                .map(|suffix| suffix.text(true).to_owned())
                .filter(|said| {
                    said.ends_with(" control")
                        && nouns
                            .iter()
                            .all(|noun| noun.suffixes.last().is_some_and(|s| s.text(true) == said))
                });
            if shared.is_some() {
                for noun in &mut nouns {
                    noun.suffixes.pop();
                }
            }
            let alternatives: Vec<_> = nouns.iter().map(|noun| noun.plural(kind)).collect();
            let named = list(&alternatives, "and/or");
            match shared {
                Some(said) => format!("{named} {said}"),
                None => named,
            }
        } else {
            // "Creatures and/or planeswalkers your opponents control".
            noun.phrase_joined(kind, true, "and/or")
        };
        format!("{count} {other}{target_word}{names}")
    }
}

/// The number a prompt says after "up to" for a pick of at most `total` targets, or `None` for
/// "any number of" and for a pick that must take a target. A limit printed on the card is in
/// words ("up to two creatures"); X, or a number the ability carries, is in figures ("up to 2
/// creatures"). A division (`divided`) with no limit of its own says "any number of", because
/// only its total limits it, and one that prints a limit says it in words.
fn target_limit(spec: TargetSpec, total: u8, divided: bool) -> Option<String> {
    if spec.required() > 0 || spec.count == u8::MAX {
        None
    } else if divided {
        // Each target gets at least one (see CR 601.2d), so a limit no lower than the total
        // limits nothing. A limit of X or a carried number keeps no `count` of its own.
        (spec.count < total && !spec.up_to_x && !spec.up_to_carried).then(|| number(spec.count))
    } else if spec.up_to_carried || spec.up_to_x {
        Some(total.to_string())
    } else {
        Some(number(total))
    }
}
