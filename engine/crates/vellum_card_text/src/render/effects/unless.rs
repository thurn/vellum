//! "[Something happens] unless [a player] pays [a cost]".

use super::super::clauses::{subject_of, third_person};
use super::super::filters::Kind;
use super::super::{Ctx, words};
use crate::ChosenKind;
use crate::Filter;
use crate::cost::{Cost, CostAction, CostPart};
use crate::effect::{Amount, Condition, Effect, KeywordEffect, Objects, Players, PlayersEffect};
use crate::ids::Zone;

impl Ctx {
    /// What follows "unless" in "[effect] unless [player] pays [cost]", such as "you discard
    /// a basic land card" or "its controller pays {3}" (CR 118.12a).
    pub(in crate::render) fn unless(&mut self, player: Players, who: &str, cost: Cost) -> String {
        let they = player == Players::ThatPlayer && self.group.is_some();
        let who = if they { "they" } else { who };
        let bare_verb = player == Players::You || who == "they";
        // "Unless that player pays {1} or 1 life."
        if let Some((life, mana)) = cost.life_or_mana() {
            let pays = if bare_verb { "pay" } else { "pays" };
            return format!("{who} {pays} {} or {life} life", words::mana_text(mana));
        }
        // "Unless they pay {B} or {3}".
        if let Some(ways) = cost.mana_choice() {
            let pays = if bare_verb { "pay" } else { "pays" };
            let ways: Vec<String> = (ways.iter())
                .map(|way| words::mana_text(way.mana))
                .collect();
            return format!("{who} {pays} {}", words::list(&ways, "or"));
        }
        if let [CostPart::OneOf(alternatives)] = cost.parts() {
            let yours = player == Players::You;
            let either = self.either(alternatives, bare_verb, yours);
            return format!("{who} {either}");
        }
        if cost.parts().is_empty() {
            let pays = if bare_verb { "pay" } else { "pays" };
            return format!("{who} {pays} {}", words::mana_text(cost.mana));
        }
        // "Unless you waterbend {2}" (CR 701.67a).
        if cost.waterbends().is_some() {
            let bends = if bare_verb { "waterbend" } else { "waterbends" };
            return format!("{who} {bends} {}", words::mana_text(cost.mana));
        }
        // "Unless its controller discards their hand": the hand is the payer's.
        if matches!(cost.parts(), [CostPart::DiscardHand]) && player != Players::You {
            let discards = if bare_verb { "discard" } else { "discards" };
            return format!("{who} {discards} their hand");
        }
        // "Unless its controller pays {1} and 1 life": one payment of both.
        if let [CostPart::Life(life)] = cost.parts()
            && !cost.mana.is_zero()
        {
            let pays = if bare_verb { "pay" } else { "pays" };
            return format!(
                "{who} {pays} {} and {life} life",
                words::mana_text(cost.mana)
            );
        }
        let actions = self.cost_actions(cost);
        let actions = if bare_verb {
            actions
        } else {
            actions
                .iter()
                .map(|action| third_person(action))
                .collect::<Vec<_>>()
        };
        let choice = match cost.parts() {
            // "Unless you sacrifice a Forest": your own choice goes unsaid.
            [CostPart::Chosen(CostAction::Sacrifice, _)] if player != Players::You => {
                " of their choice"
            }
            _ => "",
        };
        format!("{who} {}{choice}", words::list(&actions, "and"))
    }

    /// "sacrifices a nonland permanent of their choice or discards a card": each of
    /// `alternatives`, its verb as `who` takes it.
    fn either(&mut self, alternatives: &[Cost], bare_verb: bool, yours: bool) -> String {
        let each: Vec<String> = alternatives
            .iter()
            .map(|cost| {
                if matches!(cost.parts(), [CostPart::DiscardHand]) && !yours {
                    return (if bare_verb {
                        "discard their hand"
                    } else {
                        "discards their hand"
                    })
                    .to_owned();
                }
                let mut actions = self.cost_actions(*cost);
                if !bare_verb {
                    actions = actions.iter().map(|action| third_person(action)).collect();
                }
                let mut said = words::list(&actions, "and");
                if matches!(cost.parts(), [CostPart::Chosen(CostAction::Sacrifice, _)]) {
                    said.push_str(if yours {
                        " of your choice"
                    } else {
                        " of their choice"
                    });
                }
                said
            })
            .collect();
        words::list(&each, "or")
    }

    /// "For each blight counter on it, each opponent loses 4 life unless that player
    /// sacrifices a nonland permanent of their choice or discards a card."
    pub(in crate::render) fn lose_unless_each(
        &mut self,
        players: Players,
        times: Amount,
        life: u8,
        cost: Cost,
    ) -> String {
        let each = if times == Amount::Fixed(1) {
            // "Each opponent loses 3 life unless that player ...".
            None
        } else if let Amount::Counters(on, kind) = times {
            Some(if on == Objects::This {
                // The instruction before put the counters on "it".
                format!("for each {} counter on it", kind.name())
            } else {
                self.for_each_counter(on, kind)
            })
        } else {
            Some(format!("for each of {}", self.amount(times)))
        };
        let who = self.player(players);
        let actions = match cost.parts() {
            [CostPart::OneOf(alternatives)] => self.either(alternatives, false, false),
            _ => self.either(std::slice::from_ref(&cost), false, false),
        };
        let each = each.map_or(String::new(), |each| format!("{each}, "));
        format!("{each}{who} loses {life} life unless that player {actions}")
    }

    /// "Each opponent may sacrifice a nonland permanent of their choice or discard a card. Then
    /// this creature deals damage equal to its power to each opponent who didn't sacrifice a
    /// permanent or discard a card this way." ([`Effect::EachMayPay`]).
    pub(super) fn each_may_pay(
        &mut self,
        players: Players,
        cost: Cost,
        then_unpaid: &Effect,
    ) -> Vec<String> {
        let who = self.player(players);
        // "Each opponent sacrifices a permanent of their choice unless they pay {2}."
        if cost.parts().is_empty() {
            self.unpaid = Some(who);
            let mut then = self.effect(then_unpaid);
            self.unpaid = None;
            if let Some(last) = then.last_mut() {
                last.push_str(" unless they pay ");
                last.push_str(&words::mana_text(cost.mana));
            }
            return then;
        }
        let alternatives = match cost.parts() {
            [CostPart::OneOf(alternatives)] => alternatives,
            _ => std::slice::from_ref(&cost),
        };
        let offered = self.either(alternatives, true, players == Players::You);
        // What wasn't done names no kind: "didn't sacrifice a permanent or discard a card".
        let did: Vec<String> = alternatives
            .iter()
            .map(|cost| {
                if matches!(cost.parts(), [CostPart::Chosen(CostAction::Sacrifice, _)]) {
                    "sacrifice a permanent".to_owned()
                } else if matches!(cost.parts(), [CostPart::DiscardHand]) && players != Players::You
                {
                    "discard their hand".to_owned()
                } else {
                    words::list(&self.cost_actions(*cost), "and")
                }
            })
            .collect();
        let did = words::list(&did, "or");
        self.unpaid = Some(format!("{who} who didn't {did} this way"));
        let mut then = self.effect(then_unpaid);
        self.unpaid = None;
        super::super::clauses::prefix(&mut then, "then ");
        then.insert(0, format!("{who} may {offered}"));
        then
    }

    /// "That player sacrifices that creature": the sacrifice of a permanent that another player
    /// controls, while they still do.
    pub(super) fn sacrificed_while_theirs(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::WasControlledBy(of, &Players::ThatPlayer),
            &Effect::Sacrifice(Objects::Matching(&moved, Filter::Any)),
            None,
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        (of == moved).then(|| {
            let who = self.player(Players::ThatPlayer);
            vec![format!("{who} sacrifices {}", self.objects(moved))]
        })
    }

    /// An [`Effect::Unless`] or an [`Effect::UnlessAny`].
    pub(super) fn unless_form(&mut self, instruction: &Effect) -> Vec<String> {
        if let Effect::Unless {
            effect,
            player,
            cost,
        } = *instruction
        {
            // "That player sacrifices it unless they pay {X}": the sacrifice of a permanent
            // that another player controls, while they still do.
            if let Effect::If {
                condition: Condition::WasControlledBy(of, &Players::ThatPlayer),
                then: &Effect::Sacrifice(Objects::Matching(&moved, Filter::Any)),
                otherwise: None,
            } = *effect
                && of == moved
                && player == Players::ThatPlayer
            {
                let who = self.player(player);
                let unless = self.unless(player, &who, cost);
                return vec![format!("{who} sacrifices it unless {unless}")];
            }
            if let Some(clauses) = self.sacrifice_of_an_opponents_choice(effect, player, cost) {
                return clauses;
            }
            return self
                .offered_before_return(effect, player, cost)
                .unwrap_or_else(|| self.unless_clauses(effect, player, cost));
        }
        let Effect::UnlessAny {
            effect,
            players,
            cost,
        } = *instruction
        else {
            unreachable!("an unless instruction");
        };
        // "Put that card into your hand unless any opponent pays 3 life."
        let who = if players == Players::EachOpponent {
            "any opponent"
        } else {
            "any player"
        };
        // "Any player may pay {1}. If no one does, ...", as an older card words it.
        if (self.wording).is_some_and(|wording| wording.offers_first()) && cost.parts().is_empty() {
            let mut clauses = self.effect(effect);
            if let Some(first) = clauses.first_mut() {
                first.insert_str(0, "if no one does, ");
            }
            let mana = words::mana_text(cost.mana);
            clauses.insert(0, format!("{who} may pay {mana}"));
            return clauses;
        }
        let mut clauses = self.effect(effect);
        let unless = self.unless(players, who, cost);
        match clauses.last_mut() {
            Some(last) => {
                last.push_str(" unless ");
                last.push_str(&unless);
            }
            None => clauses.push(format!("unless {unless}")),
        }
        clauses
    }

    /// "Unless you pay {B}{B}{B}, tap this creature and sacrifice a land of an opponent's choice":
    /// the opponent is chosen, and then chooses among your permanents.
    fn sacrifice_of_an_opponents_choice(
        &mut self,
        effect: &Effect,
        player: Players,
        cost: Cost,
    ) -> Option<Vec<String>> {
        let Effect::Sequence(
            [
                first @ Effect::Tap(Objects::This),
                Effect::ChooseValue {
                    player: Players::You,
                    kind: ChosenKind::Player,
                    among: Some(Filter::Whose(Players::EachOpponent)),
                },
                Effect::Choose {
                    player: Players::Chosen,
                    among:
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::All([types, Filter::Whose(Players::You)]),
                        },
                    ..
                },
                Effect::Sacrifice(Objects::Those),
            ],
        ) = *effect
        else {
            return None;
        };
        let tap = self.effect(first).join(", ");
        let noun = self.noun(*types, Kind::Permanent);
        let object = words::with_article(&noun.singular(Kind::Permanent));
        let who = self.player(player);
        let unless = self.unless(player, &who, cost);
        Some(vec![format!(
            "unless {unless}, {tap} and sacrifice {object} of an opponent's choice"
        )])
    }

    /// "Counter target spell unless its controller pays {3}".
    pub(super) fn unless_clauses(
        &mut self,
        effect: &Effect,
        player: Players,
        cost: Cost,
    ) -> Vec<String> {
        let sacrifice = matches!(cost.parts(), [CostPart::Chosen(CostAction::Sacrifice, _)]);
        self.state_you |=
            sacrifice && subject_of(effect) == Some(Players::You) && player != Players::You;
        let mut clauses = self.effect(effect);
        self.state_you = false;
        let who = match (effect, player) {
            (Effect::Counter(spells), Players::ControllerOf(of)) if *spells == of => {
                // "Counter target spell or ability unless its controller pays {3}".
                if let Some(first) = clauses.first_mut() {
                    *first = first.replace(super::control::ANY_ONE_LISTED, super::control::ANY_ONE);
                }
                "its controller".to_owned()
            }
            _ => self.player(player),
        };
        // "Target opponent loses 3 life unless they sacrifice ... or discard a card."
        let who = if matches!(cost.parts(), [CostPart::OneOf(_)])
            && player != Players::You
            && subject_of(effect) == Some(player)
        {
            "they".to_owned()
        } else {
            who
        };
        let unless = self.unless(player, &who, cost);
        match clauses.first_mut() {
            // "Unless you pay {R}, whenever this creature blocks or becomes blocked by a creature
            // this combat, ...".
            Some(first) if matches!(effect, Effect::GrantTrigger { .. }) => {
                *first = format!("unless {unless}, {}", words::uncapitalized(first));
            }
            Some(first) => {
                first.push_str(" unless ");
                first.push_str(&unless);
            }
            None => clauses.push(format!("unless {unless}")),
        }
        clauses
    }

    /// "Whenever a creature an opponent controls dies, they may pay 3 life. If they don't,
    /// return that card under your control": life paid to keep a dead creature from coming
    /// back is offered in a sentence of its own.
    pub(super) fn offered_before_return(
        &mut self,
        effect: &Effect,
        player: Players,
        cost: Cost,
    ) -> Option<Vec<String>> {
        let (Effect::PutOntoBattlefield(_), [CostPart::Life(life)]) = (effect, cost.parts()) else {
            return None;
        };
        if player != Players::ControllerOf(Objects::TriggeredOn) {
            return None;
        }
        let mut clauses = self.effect(effect);
        super::super::clauses::prefix(&mut clauses, "if they don't, ");
        clauses.insert(0, format!("they may pay {life} life"));
        Some(clauses)
    }

    /// "... unless its controller pays {X}. If that player doesn't, they tap all lands with
    /// mana abilities they control and lose all unspent mana.": what is done to the player who
    /// didn't pay names them as its subject.
    pub(in crate::render) fn unpaid_tap_out(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            unless @ Effect::Unless { player, .. },
            Effect::If {
                condition,
                then:
                    Effect::Sequence(
                        [
                            Effect::Tap(Objects::InZoneOf {
                                zone: Zone::Battlefield,
                                players,
                                filter,
                            }),
                            Effect::Keyword(KeywordEffect::Players(
                                PlayersEffect::LoseUnspentMana(emptied),
                            )),
                        ],
                    ),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let player = *player;
        if *condition != Condition::Not(&Condition::Did)
            || player == Players::You
            || **players != player
            || *emptied != player
        {
            return None;
        }
        let mut clauses = self.effect(unless);
        let tapped = self.tap(Objects::All {
            zone: Zone::Battlefield,
            filter: *filter,
        });
        clauses.push(format!(
            "if that player doesn't, they {tapped} they control and lose all unspent mana"
        ));
        Some(clauses)
    }
}
