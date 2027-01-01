//! Instructions that Oracle text says as one, written from the several instructions that
//! carry them.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{number, with_article};
use crate::cost::CostAction;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, PickLimit, Players, Taken};
use crate::filter::Filter;
use crate::{
    Arrival, CardDef, CastingKind, CounterKind, Duration, Governed, PlayerRules, RuleChange, Stat,
    TargetSpec, When, Zone,
};
use vellum_card::CounterEffect;

mod copied_cards;
mod player_actions;

impl Ctx {
    /// A run of instructions said as a whole, if it is one of the shapes below.
    pub(super) fn whole_shape(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.damage_then_losses(effects)
            .or_else(|| self.either_players_creatures_cant_block(effects))
            .or_else(|| self.opponents_then_you(effects))
            .or_else(|| self.counter_then_double(effects))
            .or_else(|| self.graveyard_the_rest_for_tokens(effects))
            .or_else(|| self.cast_if_same_mana_value(effects))
            .or_else(|| self.draw_for_each_who_cannot_discard(effects))
            .or_else(|| self.draw_for_each_manifested(effects))
            .or_else(|| self.look_then_take_if_you_do(effects))
            .or_else(|| self.copy_of_exiled_while_attached(effects))
            .or_else(|| self.copy_of_card_just_exiled(effects))
            .or_else(|| self.copies_of_card_just_revealed(effects))
            .or_else(|| self.copies_of_card_chosen(effects))
            .or_else(|| self.same_is_true(effects))
            .or_else(|| self.penalty_unless_permanents_paid(effects))
            .or_else(|| self.taken_then_the_rest(effects))
            .or_else(|| self.sacrifice_for_top_cards(effects))
            .or_else(|| self.chosen_player_until_their_turn(effects))
            .or_else(|| self.chosen_from_graveyard_top(effects))
            .or_else(|| self.sector_of_your_choice(effects))
            .or_else(|| self.labelled_attackers_restricted(effects))
            .or_else(|| self.most_voted_exiled(effects))
            .or_else(|| self.secret_creature_vote_result(effects))
            .or_else(|| self.remove_counters_then_draw_and_lose_life(effects))
            .or_else(|| self.payment_sentences(effects))
            .or_else(|| self.one_color_spent_as_any(effects))
    }

    /// "Until end of turn, you may spend white mana as though it were mana of any color.", which is a
    /// change of its own for each of the other colors ([`Governed::SpendColorAsColor`]).
    fn one_color_spent_as_any(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let as_color = |effect: &Effect| {
            if let Effect::ChangeRule {
                rule:
                    &RuleChange {
                        players: Players::You,
                        what: Governed::SpendColorAsColor { from, to },
                        when: When::AsUsual,
                    },
                duration,
            } = *effect
            {
                Some((from, to, duration))
            } else {
                None
            }
        };
        let first = (effects.iter()).position(|effect| as_color(effect).is_some())?;
        let (before, changes) = effects.split_at(first);
        let (from, _, duration) = as_color(changes.first()?)?;
        let others = (crate::ManaColor::ALL.into_iter().take(5)).filter(|&to| to != from);
        let (changes, rest) = changes.split_at_checked(4)?;
        let said = changes.iter().map(as_color);
        if !said.eq(others.map(|to| Some((from, to, duration)))) {
            return None;
        }
        let mut clauses = self.sequence(before);
        clauses.push(format!(
            "{}you may spend {} mana as though it were mana of any color",
            self.duration_prefix(duration),
            super::super::words::mana_color(from)
        ));
        clauses.extend(self.sequence(rest));
        Some(clauses)
    }

    /// "Choose target opponent. Until that player's next turn, they gain protection from everything
    /// and their life total can't change. All nonland permanents they control phase out." The player
    /// is chosen in a sentence of its own, and is "they" from then on.
    fn chosen_player_until_their_turn(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        players: them @ Players::Target(n),
                        what: Governed::Player(changes),
                        when: When::AsUsual,
                    },
                duration: Duration::UntilTheirNextTurn(until),
            },
            Effect::PhaseOut(Objects::InZoneOf {
                zone: Zone::Battlefield,
                players: whose,
                filter,
            }),
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        let both = PlayerRules::LIFE_CANT_CHANGE.union(PlayerRules::PROTECTION_FROM_EVERYTHING);
        if *until != them || *whose != them || *changes != both {
            return None;
        }
        let target = *self.targets.get(n.index())?;
        let chosen = self.target_phrase(target);
        let kind = Kind::Permanent;
        let permanents = self.noun(*filter, kind).plural(kind);
        let mut clauses = vec![
            format!("choose {chosen}"),
            "until that player's next turn, they gain protection from everything and their life \
             total can't change"
                .to_owned(),
            format!("all {permanents} they control phase out"),
        ];
        clauses.extend(self.sequence(rest));
        Some(clauses)
    }

    /// "For each player, choose target permanent that player controls. Those players sacrifice
    /// those permanents. Each player who sacrificed a permanent this way reveals the top card of
    /// their library, then puts it onto the battlefield if it's a permanent card."
    fn sacrifice_for_top_cards(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Sacrifice(named @ Objects::Target(n)),
            Effect::Reveal(Objects::LibraryTop {
                players: who @ Players::SacrificedThisWay,
                count: Amount::Fixed(1),
            }),
            Effect::PutOntoBattlefield(onto),
        ] = effects
        else {
            return None;
        };
        let spec = *self.targets.get(n.index()).filter(|spec| spec.one_each())?;
        let Objects::Matching(Objects::Those, filter) = onto.objects else {
            return None;
        };
        if **onto != crate::effect::build::onto_battlefield(onto.objects) {
            return None;
        }
        let lead = self.per_lead(*named);
        let chosen = self.target_phrase(spec);
        let things = self
            .noun(spec.filter, Kind::Permanent)
            .plural(Kind::Permanent);
        let who = self.player(**who);
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        Some(vec![
            format!("{lead}choose {chosen}"),
            format!("those players sacrifice those {things}"),
            format!(
                "{who} reveals the top card of their library, then puts it onto the battlefield \
                 if it's {card}"
            ),
        ])
    }

    /// "Up to two target players each manifest two cards from their hands. For each card manifested
    /// this way, you draw a card": each player chooses their cards and manifests them, and the
    /// count of all of them follows.
    fn draw_for_each_manifested(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ForEachPlayer {
                players,
                effect: Effect::Sequence([choose, Effect::Manifest(manifest)]),
                ..
            },
            Effect::Draw {
                player: Players::You,
                count: Amount::Count(Objects::Those),
            },
        ] = effects
        else {
            return None;
        };
        let Effect::ChooseCards {
            player: Players::ThatPlayer,
            among:
                Objects::InZoneOf {
                    zone: Zone::Hand,
                    players: Players::ThatPlayer,
                    filter: Filter::Any,
                },
            count: Amount::Fixed(n),
            limit: PickLimit::Exactly,
            ..
        } = choose
        else {
            return None;
        };
        if (manifest.player, manifest.cards) != (Players::ThatPlayer, Objects::Those) {
            return None;
        }
        if manifest.way.enter_together() {
            return None;
        }
        let (verb, _) = manifest.way.verbs();
        let who = self.player(*players);
        let cards = if *n == 1 {
            "a card from their hand".to_owned()
        } else {
            format!("{} cards from their hands", number(*n))
        };
        Some(vec![
            format!("{who} each {verb} {cards}"),
            format!("for each card {verb}ed this way, you draw a card"),
        ])
    }

    /// "Target opponent chooses one of the top two cards of your graveyard. Exile that card and put
    /// the other one into your hand": once the chosen card is gone, the other is the top card.
    fn chosen_from_graveyard_top(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choose {
                player,
                among: among @ Objects::TopOfYourGraveyard(2),
                optional: false,
                ..
            },
            Effect::Exile(Objects::Those),
            Effect::ReturnToHand(Objects::TopOfYourGraveyard(1)),
        ] = effects
        else {
            return None;
        };
        let mut said = self.choose(player, among, false);
        said.push("exile that card and put the other one into your hand".to_owned());
        Some(said)
    }

    /// "Look at the top seven cards of your library. Then you may sacrifice a creature. If you do,
    /// you may put a creature card with mana value X or less from among those cards onto the
    /// battlefield, where X is 1 plus the sacrificed creature's mana value. Put the rest on the
    /// bottom of your library in a random order." Where nothing was
    /// sacrificed, the definition puts the top seven cards on the bottom, which are the same
    /// cards, as nothing has happened since the look.
    fn look_then_take_if_you_do(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            look @ Effect::LookAt {
                player: Players::You,
                cards:
                    Objects::LibraryTop {
                        players: Players::You,
                        count: Amount::Fixed(first),
                    },
            },
            may @ Effect::May {
                player: Players::You,
                ..
            },
            Effect::If {
                condition: Condition::Did,
                then:
                    take @ Effect::Dig {
                        player: Players::You,
                        library: None,
                        look: Amount::Fixed(again),
                        take: Taken::ChooseLooked(_),
                        top: 0,
                        rest,
                        ..
                    },
                otherwise:
                    Some(Effect::Dig {
                        player: Players::You,
                        library: None,
                        look: Amount::Fixed(otherwise),
                        take: Taken::None,
                        top: 0,
                        rest: left,
                        ..
                    }),
            },
        ] = effects
        else {
            return None;
        };
        if first != again || first != otherwise || rest != left {
            return None;
        }
        let mut clauses = self.effect(look);
        let mut asked = self.effect(may);
        super::prefix(&mut asked, "then ");
        clauses.extend(asked);
        let mut taken = self.effect(take);
        super::prefix(&mut taken, "if you do, ");
        clauses.extend(taken);
        Some(clauses)
    }

    /// "Put a +1/+1 counter on target creature you control, then double the number of +1/+1
    /// counters on each creature that had a +1/+1 counter put on it this way."
    fn counter_then_double(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::AddCounters {
                objects,
                kind: CounterKind::PlusOne,
                count: Amount::Fixed(1),
            },
            Effect::Counters(CounterEffect::DoubleCounters {
                objects: Objects::Those | Objects::GotCounters,
                kind: Some(CounterKind::PlusOne),
            }),
        ] = effects
        else {
            return None;
        };
        let what = self.objects(*objects);
        let name = CounterKind::PlusOne.name();
        Some(vec![format!(
            "put a {name} counter on {what}, then double the number of {name} counters on each \
             creature that had a {name} counter put on it this way"
        )])
    }

    /// "If any of those cards remain exiled, put them into your graveyard, then create a token
    /// for each card put into your graveyard this way", in a delayed ability that carries the
    /// cards an earlier instruction exiled.
    fn graveyard_the_rest_for_tokens(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::PutIntoGraveyard(Objects::Carried),
            Effect::CreateTokens {
                player: Players::You,
                token,
                count:
                    Amount::Count(Objects::Matching(Objects::Those, Filter::InZone(Zone::Graveyard))),
                arrival,
            },
        ] = effects
        else {
            return None;
        };
        if !self.carries_exiled() {
            return None;
        }
        let one = self.created_tokens(token, Amount::Fixed(1), *arrival);
        let for_each = " for each card put into your graveyard this way";
        let tokens = match one.split_once(" with \"") {
            Some((token, quoted)) => format!("{token}{for_each} with \"{quoted}"),
            None => format!("{one}{for_each}"),
        };
        Some(vec![format!(
            "if any of those cards remain exiled, put them into your graveyard, then create \
             {tokens}"
        )])
    }

    /// "If you do, you may cast that card without paying its mana cost if the two spells have
    /// the same mana value": the condition on the two spells stands after the instruction.
    fn cast_if_same_mana_value(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            first @ Effect::May { .. },
            Effect::If {
                condition: Condition::Did,
                then:
                    Effect::If {
                        condition:
                            Condition::Compare(
                                Amount::ManaValue(Objects::Those),
                                Comparison::Equal,
                                Amount::ManaValue(Objects::TriggeredOn),
                            ),
                        then: cast @ Effect::MayCast { .. },
                        otherwise: None,
                    },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(first);
        let cast = self.effect(cast).join(". ");
        clauses.push(format!(
            "if you do, {cast} if the two spells have the same mana value"
        ));
        Some(clauses)
    }

    /// "Each opponent discards a card. For each opponent who can't, you draw a card": every
    /// player told to discard a card less the cards discarded.
    fn draw_for_each_who_cannot_discard(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            discard @ Effect::Discard {
                player: told,
                count: Amount::Fixed(1),
            },
            Effect::Draw {
                player: Players::You,
                count:
                    Amount::Difference(
                        Amount::PlayersWho(counted, Condition::All([])),
                        Amount::ThatMany,
                    ),
            },
        ] = effects
        else {
            return None;
        };
        if told != counted || *told != Players::EachOpponent {
            return None;
        }
        let mut clauses = self.effect(discard);
        clauses.push("for each opponent who can't, you draw a card".to_owned());
        Some(clauses)
    }

    /// "Choose target creature with mana value 3 or less. If this spell was kicked, instead
    /// choose target creature. Exile the chosen creature, then ...": two targets, of which the
    /// cost paid says which is asked, and the same instructions for either.
    pub(super) fn chosen_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        // Oracle text says a promised gift's other target with its instruction instead.
        let (Condition::Paid(kind @ CastingKind::Kicker), Some(otherwise)) = (condition, otherwise)
        else {
            return None;
        };
        let [first, second] = *self.targets else {
            return None;
        };
        if !asked_by(first, second, kind) || self.mentioned.iter().any(|&said| said) {
            return None;
        }
        let phrases = [self.target_phrase(first), self.target_phrase(second)];
        let mut said = [0, 1].into_iter().map(|index| {
            let mut one = [true; 2];
            one.swap_with_slice(&mut self.mentioned);
            let effect = if index == 0 { otherwise } else { then };
            let text = self.effect(effect).join(", then ");
            one.swap_with_slice(&mut self.mentioned);
            text
        });
        let (unpaid, paid) = (said.next()?, said.next()?);
        if unpaid != paid {
            return None;
        }
        let noun = self
            .noun(second.filter, Kind::Permanent)
            .singular(Kind::Permanent);
        let chosen = format!("the chosen {noun}");
        let body = ["it", "that creature", "that permanent"]
            .into_iter()
            .find_map(|named| {
                let verb = unpaid.split_once(' ')?.0;
                let lead = format!("{verb} {named}");
                unpaid
                    .starts_with(&lead)
                    .then(|| unpaid.replacen(&lead, &format!("{verb} {chosen}"), 1))
            })?;
        self.mentioned = vec![true; 2];
        let condition = self.condition(condition);
        Some(vec![
            format!("choose {}", phrases[0]),
            format!("if {condition}, instead choose {}", phrases[1]),
            body,
        ])
    }

    /// "Destroy target creature or enchantment. If an enchantment was destroyed this way, you
    /// lose 2 life." The type is read while the target is still on the battlefield, and the
    /// destruction is the same either way.
    pub(in crate::render) fn destroyed_if_it_is(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Is(Objects::Target(target), filter),
            Effect::Sequence(
                [
                    Effect::Destroy {
                        objects: Objects::Target(first),
                        regeneration,
                    },
                    Effect::If {
                        condition:
                            Condition::Compare(
                                Amount::DestroyedThisWay,
                                Comparison::MoreThan,
                                Amount::Fixed(0),
                            ),
                        then: after,
                        otherwise: None,
                    },
                ],
            ),
            Some(
                plain @ Effect::Destroy {
                    objects: Objects::Target(second),
                    regeneration: same,
                },
            ),
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        if *first != target || *second != target || regeneration != same {
            return None;
        }
        let mut clauses = self.effect(plain);
        let what = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let after = self.effect(after).join(", then ");
        clauses.push(format!("if {what} was destroyed this way, {after}"));
        Some(clauses)
    }

    /// "Create three tokens. If this spell's sneak cost was paid, they enter tapped and
    /// attacking.": the same tokens on both branches, which differ in how they arrive.
    pub(in crate::render) fn paid_tokens_arrive(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Paid(CastingKind::Sneak),
            Effect::CreateTokens {
                player,
                token,
                count,
                arrival,
            },
            Some(
                plain @ Effect::CreateTokens {
                    player: plain_player,
                    token: plain_token,
                    count: plain_count,
                    arrival: Arrival::NONE,
                },
            ),
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        // Only a defender that the controller chooses is left unsaid.
        if player != plain_player
            || count != plain_count
            || !std::ptr::eq::<CardDef>(*token, *plain_token)
            || *arrival != Arrival::attacking(Players::EachOpponent)
        {
            return None;
        }
        let mut clauses = self.effect(plain);
        let enters = if *count == Amount::Fixed(1) {
            "it enters"
        } else {
            "they enter"
        };
        let condition = self.condition(condition);
        clauses.push(format!("if {condition}, {enters} tapped and attacking"));
        Some(clauses)
    }

    /// "Create a Blood token. If you sacrificed an Angel this way, create a number of Blood
    /// tokens equal to its toughness instead": more of the token the other branch makes.
    pub(super) fn sacrificed_tokens_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Is(Objects::Paid(CostAction::Sacrifice), Filter::SubtypeWord(word)) =
            condition
        else {
            return None;
        };
        let (
            Effect::CreateTokens {
                token: more,
                count: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
                ..
            },
            Some(instruction @ Effect::CreateTokens { token: one, .. }),
        ) = (then, otherwise)
        else {
            return None;
        };
        if !std::ptr::eq::<CardDef>(*more, *one) {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let name = more.front().name.trim_end_matches(" Token");
        let what = with_article(word.read(&self.words).name());
        clauses.push(format!(
            "if you sacrificed {what} this way, create a number of {name} tokens equal to its \
             toughness instead"
        ));
        Some(clauses)
    }

    /// "Remove any number of counters from among permanents on the battlefield. You draw cards and
    /// lose life equal to the number of counters removed this way."
    fn remove_counters_then_draw_and_lose_life(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Choice(crate::effect::ChoiceEffect::Counters(
                crate::effect::CounterChoice::RemoveAnyKindsAmong { among },
            )),
            Effect::WithSavedCount(
                Amount::ThatMany,
                Effect::Sequence(
                    [
                        Effect::Draw {
                            player: Players::You,
                            count: Amount::Carried,
                        },
                        Effect::LoseLife {
                            player: Players::You,
                            amount: Amount::Carried,
                        },
                    ],
                ),
            ),
        ] = effects
        else {
            return None;
        };
        let among_text = self.several(*among, false);
        let among_text = if matches!(
            among,
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Any,
            }
        ) {
            format!("{among_text} on the battlefield")
        } else {
            among_text
        };
        self.plural = false;
        Some(vec![
            format!("remove any number of counters from among {among_text}"),
            "you draw cards and lose life equal to the number of counters removed this way"
                .to_owned(),
        ])
    }
}

/// Whether `first` is the target only while a cost of this kind is not paid, and `second` only
/// while it is.
fn asked_by(first: TargetSpec, second: TargetSpec, kind: CastingKind) -> bool {
    first.unless_paid == Some(kind) && second.if_paid == Some(kind)
}

/// Whether `condition` asks that a target's power be the greatest among all creatures.
pub(super) fn greatest_power_of_all(condition: Condition) -> bool {
    let Condition::Compare(
        Amount::Power(Objects::Target(_)),
        Comparison::AtLeast,
        Amount::Greatest(Stat::Power, &Objects::All { zone, filter }),
    ) = condition
    else {
        return false;
    };
    zone == crate::Zone::Battlefield && filter == Filter::Types(crate::Types::CREATURE)
}
