//! What the instruction before did, where an amount after it counts that: "life equal to the
//! life lost this way", "for each creature card put into a graveyard this way".

use super::Ctx;
use super::filters::{Kind, Noun};
use crate::effect::{Amount, Effect, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::render::words::with_article;
use crate::trigger::TriggerEvent;
use crate::{AbilityIx, Arrival, CardDef, ChosenKind, Condition, Stat, Types, Zone};
use vellum_card::DamageInstruction;

/// Whether `amount` is the count of creatures you control, attacking or not, which `lose_life`
/// writes as "1 life for each creature you control".
fn is_creatures_you_control(amount: Amount) -> bool {
    matches!(
        amount,
        Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(parts),
        }) if parts.contains(&Filter::Types(Types::CREATURE))
            && parts.contains(&Filter::Whose(&Players::You))
            && (parts.len() == 2 || parts.len() == 3 && parts.contains(&Filter::Attacking))
    )
}

/// "Choose a color, then you gain 1 life for each permanent of that color": the color just
/// chosen is "that color", and no zone is named.
pub(super) fn chosen_color_life(effects: &[Effect]) -> Option<Vec<String>> {
    let [
        Effect::ChooseValue {
            player: Players::You,
            kind: ChosenKind::Color,
            among: None,
        },
        Effect::GainLife {
            player: Players::You,
            amount:
                Amount::Count(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Chosen(ChosenKind::Color),
                }),
        },
    ] = effects
    else {
        return None;
    };
    Some(vec![
        "choose a color, then you gain 1 life for each permanent of that color".to_owned(),
    ])
}

/// "The greatest mana value among cards discarded this way".
const GREATEST_DISCARDED: Amount =
    Amount::Greatest(Stat::ManaValue, &Objects::DiscardedBy(&Players::EachPlayer));

/// Whether `condition`, asked of each player as "you", is "discarded a card with the greatest mana
/// value among cards discarded this way".
pub(super) fn discarded_greatest(condition: &Condition) -> bool {
    *condition
        == Condition::Compare(
            Amount::Greatest(Stat::ManaValue, &Objects::DiscardedBy(&Players::You)),
            crate::Comparison::AtLeast,
            GREATEST_DISCARDED,
        )
}

impl Ctx {
    /// The players of whom [`discarded_greatest`] is asked.
    pub(super) fn who_discarded_greatest(&mut self, players: Players) -> String {
        let who = self.player(players);
        format!(
            "{who} who discarded a card with the greatest mana value among cards discarded this way"
        )
    }

    /// A life total set to twice its current value reads as "double your life total".
    pub(super) fn set_life(&mut self, player: Players, to: Amount) -> String {
        let whose = self.possessive(player);
        if matches!(to, Amount::Times(2, &Amount::Life(who)) if player == who) {
            format!("double {whose} life total")
        } else {
            format!("{whose} life total becomes {}", self.amount(to))
        }
    }

    /// Life gained, after what the instruction before did where the amount counts that.
    pub(super) fn gain_life(&mut self, player: Players, amount: Amount) -> String {
        // A destruction's "for each" counts permanents. `ThatMany` after one counts cards, two
        // for a merged creature, so it is not worded this way.
        let destroyed = match amount {
            Amount::DestroyedThisWay => Some(1),
            Amount::Times(n, &Amount::DestroyedThisWay) => Some(n),
            _ => None,
        };
        if let Some(n) = destroyed
            && let Some(noun) = self.destroyed_this_way.take()
        {
            return self.stated(player, ("gain", "gains"), |_| {
                format!("{n} life for each {noun} destroyed this way")
            });
        }
        let revealed = match amount {
            Amount::ThatMany => Some(1),
            Amount::Times(n, &Amount::ThatMany) => Some(n),
            _ => None,
        };
        if let Some(n) = revealed
            && let Some(counted) = self.counted
        {
            return self.stated(player, ("gain", "gains"), |_| {
                format!("{n} life for each {}", counted.each())
            });
        }
        // "You gain 1 life for each card exiled this way", of targeted cards.
        if let Amount::Times(n, &Amount::ThatMany) = amount
            && self.done_this_way == Some("exiled")
        {
            return self.stated(player, ("gain", "gains"), |_| {
                format!("{n} life for each card exiled this way")
            });
        }
        if amount == Amount::ThatMany {
            if let Some(cards) = self.shuffled_this_way.take() {
                return self.stated(player, ("gain", "gains"), |_| {
                    format!("life equal to {cards}")
                });
            }
            if let Some(cause) = self.lost_this_way.take() {
                return self.stated(player, ("gain", "gains"), |_| cause.to_owned());
            }
        }
        self.stated(player, ("gain", "gains"), |c| c.quantity(amount, "life"))
    }

    /// "This deals 2 damage to each creature for each Aura attached to that creature"
    /// ([`crate::DamageInstruction::DealDamageToEach`]).
    pub(super) fn damage_to_each(&mut self, to: crate::Objects, amount: Amount) -> String {
        let to = self.each_of(to);
        let this = self.this_word();
        if let Amount::Times(n, &Amount::AttachedToRecipient(&filter)) = amount {
            let what = self.attachment_noun(filter, false);
            format!("{this} deals {n} damage to {to} for each {what} attached to that creature")
        } else {
            let amount = self.amount(amount);
            format!("{this} deals damage to {to} equal to {amount}")
        }
    }

    /// Damage, which after cards were put into a hand is "1 damage ... for each card put into
    /// your hand this way".
    pub(super) fn damage_this_way(&mut self, to: Recipients, amount: Amount) -> Vec<String> {
        if amount == Amount::ThatMany && self.done_this_way == Some("put into your hand") {
            let to = self.recipients(to);
            let this = self.this_word();
            return vec![format!(
                "{this} deals 1 damage to {to} for each card put into your hand this way"
            )];
        }
        if amount == Amount::ThatMany
            && let Some(counted) = self.counted
        {
            let to = self.recipients(to);
            let this = self.this_word();
            let number = counted.number();
            return vec![format!(
                "{this} deals X damage to {to}, where X is {number}"
            )];
        }
        if let Some(clause) = self.damage_for_the_dead(to, amount) {
            return vec![clause];
        }
        let clauses = self.deal_damage(to, amount);
        self.dealt_damage_this_way |= matches!(to, Recipients::Permanents(_));
        clauses
    }

    /// "Deals X plus 3 damage to you, where X is the number of creatures that died this way", of
    /// the creatures a destruction before it put into a graveyard.
    fn damage_for_the_dead(&mut self, to: Recipients, amount: Amount) -> Option<String> {
        let Amount::Plus(
            n,
            &Amount::Count(&Objects::Matching(&Objects::Those, Filter::InZone(Zone::Graveyard))),
        ) = amount
        else {
            return None;
        };
        if !(self.destroyed_this_way.as_deref()).is_some_and(|noun| noun.ends_with("creature")) {
            return None;
        }
        // The object is the source, as it is of any damage it deals.
        self.this_named.set(true);
        let to = self.recipients(to);
        Some(format!(
            "{} deals X plus {n} damage to {to}, where X is the number of creatures that died this way",
            self.this_word()
        ))
    }

    /// "Then draws a card for each card exiled from their hand this way", after a search
    /// that counted them ([`crate::Found::ExileCounting`]). The player is the one the
    /// shuffle before it named.
    pub(super) fn draw_for_exiled(from: Zone) -> String {
        format!(
            "then draws a card for each card exiled from their {} this way",
            super::words::zone_name(from)
        )
    }

    /// Life lost, noted for a gain of that much after it.
    pub(super) fn lose_life(&mut self, player: Players, amount: Amount) -> String {
        // "Target opponent loses 1 life for each attacking creature you control. You gain
        // that much life."
        let one_loser = matches!(player, Players::Target(_));
        self.lost_this_way = Some(if one_loser && is_creatures_you_control(amount) {
            "that much life"
        } else {
            "life equal to the life lost this way"
        });
        // "You lose 2 life for each creature that died this way" names what was destroyed.
        let buried = Objects::Matching(&Objects::Those, Filter::InZone(Zone::Graveyard));
        if !matches!(amount, Amount::Times(_, &Amount::Count(&counted)) if counted == buried) {
            self.destroyed_this_way = None;
        }
        // The other chosen player loses life as well as the one who was dealt the damage.
        let verb = if player == Players::OtherChosen {
            ("also lose", "also loses")
        } else {
            ("lose", "loses")
        };
        self.stated(player, verb, |c| {
            // "Target opponent loses half their life, rounded up."
            let part = match amount {
                Amount::Half { of, round_up } => Some((of, 2, round_up)),
                Amount::Fraction {
                    of,
                    divisor,
                    round_up,
                } => Some((of, divisor, round_up)),
                _ => None,
            };
            if let Some((&Amount::Life(whose), divisor, round_up)) = part
                && whose == player
            {
                let whose = if player == Players::You {
                    "your"
                } else {
                    "their"
                };
                let direction = if round_up { "up" } else { "down" };
                let part = super::resources::part_name(divisor);
                return format!("{part} {whose} life, rounded {direction}");
            }
            // "Each player who discarded a card with the greatest mana value among cards discarded
            // this way loses life equal to that mana value."
            if amount == GREATEST_DISCARDED
                && matches!(player, Players::Who(_, condition) if discarded_greatest(condition))
            {
                return "life equal to that mana value".to_owned();
            }
            if matches!(amount, Amount::Count(_)) && !c.where_x && !is_creatures_you_control(amount)
            {
                format!("life equal to {}", c.amount(amount))
            } else {
                c.quantity(amount, "life")
            }
        })
    }

    /// A reflexive ability, which calls what it carries "X" after a cost with {X} in it, and
    /// "that spell" where it is the spell a cast trigger triggered on.
    pub(super) fn reflexive_with(
        &mut self,
        condition: Option<Condition>,
        ability: AbilityIx,
        carrying: Option<&Amount>,
        object: Option<&Objects>,
    ) -> Vec<String> {
        let life_gained = carrying == Some(&Amount::Carried)
            && self
                .trigger
                .is_some_and(|trigger| trigger.event == TriggerEvent::GainsLife);
        self.carried_x = (self.paid_x && carrying == Some(&Amount::ThatMany)) || life_gained;
        if life_gained {
            self.x_is = Some("the amount of life you gained".to_owned());
        }
        self.carried_cast_spell = object == Some(&Objects::TriggeredOn)
            && self.trigger.is_some_and(|trigger| {
                matches!(
                    trigger.event,
                    TriggerEvent::Casts
                        | TriggerEvent::CastsFrom(_)
                        | TriggerEvent::CastUsingTeamwork
                        | TriggerEvent::CastsOrCopies
                        | TriggerEvent::Copies
                )
            });
        // A power carried into the ability is named by what it is: "damage equal to its power".
        self.carried_as = carrying
            .filter(|amount| {
                matches!(
                    amount,
                    Amount::Power(_) | Amount::ManaValue(Objects::Sacrificed | Objects::Discarded)
                ) || self.discarded == Some(false)
                    && matches!(amount, Amount::ManaValue(Objects::Those))
            })
            .copied();
        // "Where X is the greatest mana value among cards discarded this way": measured from
        // the discarded cards before the ability is put on the stack.
        let discarded = self.discarded.is_some()
            && carrying == Some(&Amount::Greatest(Stat::ManaValue, &Objects::Those));
        // "When you sacrifice an Aura this way, ... a copy of that Aura".
        let sacrificed = match (condition, object) {
            (Some(Condition::Is(Objects::Sacrificed, filter)), Some(Objects::Sacrificed)) => {
                let kind = super::filters::Kind::Permanent;
                Some(self.noun(filter, kind).singular(kind))
            }
            _ => None,
        };
        self.carried_sacrificed.clone_from(&sacrificed);
        let mut clauses = if let Some(what) = sacrificed {
            let what = super::words::with_article(&what);
            self.reflexive_led(&format!("you sacrifice {what} this way"), ability, false)
        } else {
            self.reflexive(condition, ability)
        };
        self.carried_sacrificed = None;
        if discarded {
            name_discarded_x(&mut clauses);
        }
        self.carried_as = None;
        self.carried_x = false;
        self.carried_cast_spell = false;
        clauses
    }

    /// Two instructions that are one sentence.
    pub(super) fn this_way_pair(
        &mut self,
        first: &crate::effect::Effect,
        second: &crate::effect::Effect,
    ) -> Option<String> {
        self.any_opponent_may(first, second)
            .or_else(|| self.opponent_gains_control(first, second))
            .or_else(|| self.chosen_damage(first, second))
            .or_else(|| self.remove_from_either(first, second))
            .or_else(|| self.each_player_returns(first, second))
            .or_else(|| self.each_chosen_card_put(first, second))
    }

    /// "Each opponent chooses a creature card in their graveyard. Put those cards onto the
    /// battlefield under your control": each chooses in turn, and then all of them move at once.
    fn each_chosen_card_put(
        &mut self,
        choose: &crate::Effect,
        then: &crate::Effect,
    ) -> Option<String> {
        use crate::effect::Effect;
        let Effect::ForEachPlayer {
            effect:
                Effect::Choose {
                    player: Players::ThatPlayer,
                    among:
                        Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            players: Players::ThatPlayer,
                            ..
                        },
                    optional: false,
                    ..
                },
            ..
        } = choose
        else {
            return None;
        };
        let Effect::PutOntoBattlefield(onto) = then else {
            return None;
        };
        if **onto != crate::effect::build::onto_battlefield_under(Objects::Those, Players::You) {
            return None;
        }
        let chosen = self.effect(choose).join(". ");
        Some(format!(
            "{chosen}. Put those cards onto the battlefield under your control"
        ))
    }

    /// "Each player returns two land cards from their graveyard to the battlefield": each
    /// player in turn chooses the cards, and then all of them return at once.
    fn each_player_returns(
        &mut self,
        choose: &crate::Effect,
        then: &crate::Effect,
    ) -> Option<String> {
        use crate::effect::{Effect, PickLimit};
        let Effect::ForEachPlayer {
            players: Players::EachPlayer,
            effect:
                &Effect::ChooseCards {
                    player: Players::ThatPlayer,
                    among:
                        Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            players: &Players::ThatPlayer,
                            filter,
                        },
                    count: Amount::Fixed(count),
                    limit: PickLimit::Exactly,
                    ..
                },
            ..
        } = *choose
        else {
            return None;
        };
        if !matches!(then, Effect::ReturnToBattlefield(Objects::Those)) {
            return None;
        }
        let noun = self.noun(filter, Kind::Card(None));
        let cards = self.count_of(
            Amount::Fixed(count),
            &noun.singular(Kind::Card(None)),
            &noun.plural(Kind::Card(None)),
        );
        Some(format!(
            "each player returns {cards} from their graveyard to the battlefield"
        ))
    }

    /// Records the kind of permanent a return to its owner's hand names.
    pub(super) fn note_returned(&mut self, objects: Objects) {
        self.returned_this_way = None;
        if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        }
        | Objects::InZoneOf {
            zone: Zone::Battlefield,
            filter,
            ..
        } = objects
        {
            let noun = self.noun(filter, Kind::Permanent);
            self.returned_this_way = Some(noun.singular(Kind::Permanent));
        } else if let Objects::Target(spec) = objects
            && self
                .targets
                .get(spec.index())
                .is_some_and(|target| target.kind == crate::TargetKind::Permanent)
        {
            self.returned_this_way = Some("permanent".to_owned());
        }
    }

    /// "For each opponent who controlled a creature returned this way, you create two 1/1 blue
    /// Faerie creature tokens", of tokens counted by the players a condition about what the
    /// instruction before returned is true of.
    pub(super) fn tokens_for_each_who(
        &mut self,
        player: Players,
        token: &'static CardDef,
        count: Amount,
        arrival: Arrival,
    ) -> Option<String> {
        let (each, count) = if let Amount::Times(n, count) = count {
            (n, *count)
        } else {
            (1, count)
        };
        let Amount::PlayersWho(players, condition) = count else {
            return None;
        };
        if player != Players::You
            || self.returned_this_way.is_none()
            || !matches!(condition, Condition::AnyWasControlledBy(Objects::Those, _))
        {
            return None;
        }
        let (who, _) = self.players_who(players, *condition);
        let tokens = self.created_tokens(token, Amount::Fixed(each), arrival);
        self.plural = each != 1;
        Some(format!("for each {who}, you create {tokens}"))
    }

    /// "For each creature destroyed this way, its controller creates a 4/4 red Dragon creature
    /// token with flying", when each player creates one token per permanent they controlled
    /// among those destroyed by the instruction before.
    pub(super) fn tokens_for_each_controller(
        &mut self,
        player: Players,
        token: &'static CardDef,
        count: Amount,
        arrival: Arrival,
    ) -> Option<String> {
        if player != Players::EachPlayer
            || count != Amount::ThoseOf(Players::ThatPlayer)
            || (self.destroyed_target.is_none() && self.destroyed_this_way.is_none())
        {
            return None;
        }
        let kind = self.destroyed_kind();
        let tokens = self.created_tokens(token, Amount::Fixed(1), arrival);
        self.plural = false;
        Some(format!(
            "for each {kind} destroyed this way, its controller creates {tokens}"
        ))
    }

    /// What the instruction before destroyed, one of them: "planeswalker", as "for each planeswalker
    /// destroyed this way" says ([`Amount::DestroyedThisWay`]).
    pub(super) fn destroyed_kind(&self) -> String {
        let target = (self.destroyed_target.as_deref())
            .and_then(|target| target.split_once(' '))
            .map(|(_, noun)| noun.to_owned());
        (target.or_else(|| self.destroyed_this_way.clone()))
            .unwrap_or_else(|| "permanent".to_owned())
    }

    /// What `filter` matched as it left the battlefield, and the words before "destroyed this way"
    /// that say who controlled it: "nontoken creature" and " you controlled that was"
    /// ([`Amount::DestroyedMatching`], [`Amount::PowerExiledMatching`]).
    pub(super) fn kind_that_left(&mut self, filter: Filter, several: bool) -> (String, String) {
        let (mut noun, mut who) = (Noun::default(), None);
        let parts = match &filter {
            Filter::All(parts) => *parts,
            other => std::slice::from_ref(other),
        };
        for &part in parts {
            if let Filter::Whose(&players) = part {
                who = Some(match players {
                    Players::ThatPlayer => "they".to_owned(),
                    other => self.player(other),
                });
            } else {
                self.add(&mut noun, part, Kind::Permanent);
            }
        }
        let (noun, was) = if several {
            (noun.plural(Kind::Permanent), "were")
        } else {
            (noun.singular(Kind::Permanent), "was")
        };
        let whose = who.map_or_else(String::new, |who| format!(" {who} controlled that {was}"));
        (noun, whose)
    }

    /// Records the kind of permanent a destruction of every one of them names.
    pub(super) fn note_destroyed(&mut self, objects: Objects) {
        self.lost_this_way = None;
        self.destroyed_this_way = None;
        self.destroyed_target = None;
        if let Objects::Target(n) = objects
            && let Some(&spec) = self.targets.get(n.index())
        {
            let noun = self.noun(spec.filter, Kind::Permanent);
            self.destroyed_target = Some(with_article(&noun.singular(Kind::Permanent)));
        }
        if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        }
        | Objects::InZoneOf {
            zone: Zone::Battlefield,
            filter,
            ..
        } = objects
        {
            let word = if matches!(filter, Filter::AnyOf(_)) {
                "permanent".to_owned()
            } else {
                self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
            };
            self.destroyed_this_way = Some(word);
        }
    }

    /// "For each creature card put into a graveyard this way, you create a tapped 2/2 black
    /// Zombie creature token", of tokens counted from the cards a mill moved.
    pub(super) fn tokens_for_milled(
        &mut self,
        player: Players,
        token: &'static CardDef,
        count: Amount,
        arrival: Arrival,
    ) -> Option<String> {
        let Amount::Count(&Objects::Matching(&Objects::Those, filter)) = count else {
            return None;
        };
        let Filter::All(&[filter, Filter::InZone(Zone::Graveyard)]) = filter else {
            return None;
        };
        if player != Players::You || self.done_this_way != Some("milled") {
            return None;
        }
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        let token = self.created_tokens(token, Amount::Fixed(1), arrival);
        Some(format!(
            "for each {card} put into a graveyard this way, you create {token}"
        ))
    }

    /// "Any opponent may sacrifice a creature of their choice. If a player does, ..." and "any
    /// opponent may tap an untapped creature they control. If they do, ...": each opponent may in
    /// turn, and what follows happens once if any did. After a sacrifice it may also happen "if no
    /// one does".
    fn any_opponent_may(&mut self, each: &crate::Effect, then: &crate::Effect) -> Option<String> {
        use crate::cost::{CostAction, CostPart};
        use crate::effect::{Comparison, Effect};
        /// "If a player does": an opponent sacrificed something.
        const SOMEONE_DID: Condition = Condition::Compare(
            Amount::ThoseOf(Players::EachOpponent),
            Comparison::AtLeast,
            Amount::Fixed(1),
        );
        let (
            &Effect::ForEachPlayer {
                players: Players::EachOpponent,
                starting_with_you: false,
                effect: offer,
            },
            &Effect::If {
                condition,
                then,
                otherwise: None,
            },
        ) = (each, then)
        else {
            return None;
        };
        let (offered, who_did) = if let &Effect::May {
            player: Players::ThatPlayer,
            effect: sacrifice @ &Effect::SacrificeChosen { .. },
        } = offer
            && let (Some(who_did), _) | (_, Some(who_did)) = (
                (condition == SOMEONE_DID).then_some("a player does"),
                (condition == Condition::Not(&SOMEONE_DID)).then_some("no one does"),
            ) {
            let offered = self.effect(sacrifice).join(", then ");
            let offered = offered.strip_prefix("that player sacrifices ")?;
            (format!("sacrifice {offered}"), who_did)
        } else if let &Effect::MayPay {
            player: Players::ThatPlayer,
            cost,
        } = offer
            && let [CostPart::Chosen(CostAction::Tap, chosen)] = cost.parts()
            && condition == Condition::Did
        {
            let things = self.untapped_things(*chosen);
            let theirs = things.strip_suffix("you control")?;
            (format!("tap {theirs}they control"), "they do")
        } else {
            return None;
        };
        let outcome = self.effect(then).join(" and ");
        self.sacrificed = None;
        Some(format!(
            "any opponent may {offered}. If {who_did}, {outcome}"
        ))
    }

    /// "An opponent gains control of this artifact": the choice of the opponent and the change
    /// of control are one sentence.
    fn opponent_gains_control(
        &mut self,
        choose: &crate::Effect,
        modify: &crate::Effect,
    ) -> Option<String> {
        use crate::{ChosenKind, Duration, effect::Effect};
        let (
            &Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Opponent,
                among: None,
            },
            &Effect::Modify {
                objects,
                modifications: &[crate::Modification::ControlBy(&Players::Chosen)],
                duration: Duration::Indefinite,
                ..
            },
        ) = (choose, modify)
        else {
            return None;
        };
        let what = self.objects(objects);
        Some(format!("an opponent gains control of {what}"))
    }

    /// "It deals an amount of damage of your choice to you and target creature. The damage can't
    /// be prevented": a number chosen only to be dealt as damage.
    fn chosen_damage(&mut self, choose: &crate::Effect, deal: &crate::Effect) -> Option<String> {
        use crate::{ChosenKind, effect::Effect};
        let Effect::ChooseValue {
            player: Players::You,
            kind:
                ChosenKind::Number {
                    min: 0,
                    max: u8::MAX,
                },
            among: None,
        } = *choose
        else {
            return None;
        };
        let (to, unpreventable) = match *deal {
            Effect::DealDamage {
                to,
                amount: Amount::ChosenNumber,
            } => (to, false),
            Effect::Damage(DamageInstruction::DealDamageUnpreventable {
                to,
                amount: Amount::ChosenNumber,
            }) => (to, true),
            _ => return None,
        };
        let this = if self.this_is_it || self.trigger.is_some() {
            "it".to_owned()
        } else {
            self.this_word()
        };
        let recipients = match to {
            Recipients::Both(players, objects) => {
                format!("{} and {}", self.player(players), self.objects(objects))
            }
            other => self.recipients(other),
        };
        let tail = if unpreventable {
            ". The damage can't be prevented"
        } else {
            ""
        };
        Some(format!(
            "{this} deals an amount of damage of your choice to {recipients}{tail}"
        ))
    }

    /// The players whose whole hands a discard empties: "each player discards their hand".
    pub(super) fn whole_hands(cards: Objects) -> Option<Players> {
        if let Objects::InZoneOf {
            zone: Zone::Hand,
            players:
                &players @ (Players::EachPlayer
                | Players::EachOpponent
                | Players::ThatPlayer
                | Players::WithNumber(_)),
            filter: Filter::Any,
        } = cards
        {
            Some(players)
        } else {
            None
        }
    }

    /// Records `player`'s mill for the instructions that count what it put into a graveyard.
    pub(super) fn note_milled(&mut self, player: Players) {
        self.done_this_way = Some("milled");
        self.milled_theirs = player != Players::You;
    }

    /// "Put into your graveyard this way", or "their" after another player's mill.
    pub(super) fn put_into_graveyard_this_way(&self) -> String {
        let whose = if self.milled_theirs { "their" } else { "your" };
        format!("put into {whose} graveyard this way")
    }
}

/// Says the reflexive ability's "that much damage" as "X damage", and what X is.
fn name_discarded_x(clauses: &mut [String]) {
    let mut named = false;
    for clause in clauses.iter_mut() {
        if clause.contains("that much damage") {
            *clause = clause.replacen("that much damage", "X damage", 1);
            named = true;
        }
    }
    if let Some(last) = clauses.last_mut().filter(|_| named) {
        last.push_str(", where X is the greatest mana value among cards discarded this way");
    }
}
