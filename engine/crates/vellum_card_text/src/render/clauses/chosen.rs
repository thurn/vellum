//! Clauses written from a choice and the instruction that acts on the chosen object: a card
//! chosen at random and returned, a card chosen from a hand and exiled, and a permanent each
//! player chooses and sacrifices.

use super::super::filters::Kind;
use super::super::{Ctx, words};
use crate::Zone;
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::filter::Filter;

impl Ctx {
    /// A whole sequence that chooses objects and then acts on those chosen.
    pub(super) fn chosen_and_acted_on(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.chosen_then_exiled(effects)
            .or_else(|| self.each_chooses_and_exiles(effects))
            .or_else(|| self.any_number_of_counters(effects))
            .or_else(|| self.draw_and_put_up_to(effects))
            .or_else(|| self.exiled_together_and_returned(effects))
            .or_else(|| self.chosen_turned_up(effects))
    }

    /// "You may turn a creature you control face up": a choice among the face-down ones, which
    /// the text leaves unsaid, and the instruction that turns up the one chosen.
    fn chosen_turned_up(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    },
                optional: true,
                hidden: false,
                ..
            },
            Effect::TurnFaceUp(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let mut noun = self.noun(*filter, Kind::Permanent);
        noun.leave_unsaid("face-down");
        let chosen = noun.indefinite(Kind::Permanent);
        self.plural = false;
        Some(vec![format!("you may turn {chosen} face up")])
    }

    /// "Shuffle your library, then mill four cards": a shuffle of your own library names it
    /// when a mill of that library follows.
    pub(super) fn shuffle_then_mill(&mut self, shuffle: &Effect, mill: &Effect) -> Option<String> {
        let (
            Effect::Shuffle {
                player: Players::You,
            },
            Effect::Mill {
                player: Players::You,
                ..
            },
        ) = (shuffle, mill)
        else {
            return None;
        };
        let milled = self.effect(mill).join(", then ");
        self.milled_this_way = true;
        Some(format!("shuffle your library, then {milled}"))
    }

    /// "Put each creature card milled this way onto the battlefield", after a mill.
    pub(super) fn put_each_milled(&mut self, effect: &Effect) -> Option<String> {
        let Effect::PutOntoBattlefield(onto) = effect else {
            return None;
        };
        let Objects::Matching(&Objects::Those, filter) = onto.objects else {
            return None;
        };
        if onto.tapped
            || onto.attacking.is_some()
            || !onto.counters.is_empty()
            || !onto.changed.is_empty()
            || !matches!(onto.under, None | Some(Players::You))
        {
            return None;
        }
        self.milled_this_way = false;
        self.carried_milled = true;
        self.plural = true;
        let kind = super::super::filters::Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        Some(format!(
            "put each {card} milled this way onto the battlefield"
        ))
    }

    /// "Put a +1/+1 counter on a creature you control", of a choice among permanents and the
    /// counter put on the one chosen.
    pub(super) fn chosen_then_countered(
        &mut self,
        choose: &Effect,
        add: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: crate::Zone::Battlefield,
                        filter,
                    },
                optional: false,
                hidden: false,
                prompt,
            },
            &Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count,
            },
        ) = (choose, add)
        else {
            return None;
        };
        if prompt.most != 1 {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let permanent = super::super::filters::Kind::Permanent;
        let chosen = self.noun(filter, permanent).indefinite(permanent);
        let name = kind.name();
        let counters = self.count_of(
            count,
            &format!("{name} counter"),
            &format!("{name} counters"),
        );
        Some(format!("put {counters} on {chosen}"))
    }

    /// "Create a token that's a copy of a permanent you control", of a choice among permanents
    /// and a copy of the one chosen.
    pub(super) fn chosen_then_copied(&mut self, choose: &Effect, copy: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among:
                    Objects::All {
                        zone: crate::Zone::Battlefield,
                        filter,
                    },
                optional: false,
                hidden: false,
                prompt,
            },
            &Effect::CreateCopies {
                player: Players::You,
                of: Objects::Those,
                count: Amount::Fixed(1),
                except: None,
                arrival,
            },
        ) = (choose, copy)
        else {
            return None;
        };
        if prompt.most != 1 || *arrival != crate::effect::Arrival::NONE {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let permanent = super::super::filters::Kind::Permanent;
        let chosen = self.noun(filter, permanent).indefinite(permanent);
        Some(format!("create a token that's a copy of {chosen}"))
    }

    /// "Put a stun counter on one of them", of a choice among the targets and the counter put
    /// on the one chosen.
    pub(super) fn counter_on_one_of_targets(
        &mut self,
        choose: &Effect,
        add: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among: Objects::Target(spec),
                optional: false,
                ..
            },
            &Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count: Amount::Fixed(1),
            },
        ) = (choose, add)
        else {
            return None;
        };
        if !self.target_is_plural(spec) {
            return None;
        }
        let counter = super::super::words::with_article(&format!("{} counter", kind.name()));
        Some(format!("put {counter} on one of them"))
    }

    /// A card chosen at random from a zone and returned to its owner's hand.
    pub(super) fn chosen_at_random(&mut self, choose: &Effect, next: &Effect) -> Option<String> {
        let &Effect::ChooseAtRandom(Objects::InZoneOf {
            zone,
            players,
            filter,
        }) = choose
        else {
            return None;
        };
        if matches!(next, Effect::Exile(Objects::Those)) {
            self.discarded = None;
            self.those_named = None;
            self.plural = false;
            return Some(self.clause(Players::You, ("exile", "exiles"), |c| {
                let kind = super::super::filters::Kind::Card(None);
                let card = c.noun(filter, kind).indefinite(kind);
                let from = c.possessive(*players);
                format!(
                    "{card} at random from {from} {}",
                    super::super::filters::zone_name(zone)
                )
            }));
        }
        let &Effect::ReturnToHand(Objects::Those) = next else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some(self.clause(Players::You, ("return", "returns"), |c| {
            let kind = super::super::filters::Kind::Card(None);
            let card = c.noun(filter, kind).indefinite(kind);
            let from = c.possessive(*players);
            let to = if *players == Players::You {
                "your hand"
            } else {
                "its owner's hand"
            };
            format!(
                "{card} at random from {from} {} to {to}",
                super::super::filters::zone_name(zone)
            )
        }))
    }

    /// "Put five cards from your graveyard on top of your library in any order": the choice
    /// and the move are one instruction.
    pub(super) fn chosen_put_on_top(&mut self, choose: &Effect, put: &Effect) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: crate::Zone::Graveyard,
                        players: &Players::You,
                        filter: crate::Filter::Any,
                    },
                count,
                ..
            },
            &Effect::PutIntoLibrary {
                objects: Objects::Those,
                position: crate::LibraryPosition::TopAnyOrder,
            },
        ) = (choose, put)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(Players::You, ("put", "puts"), |c| {
            let cards = c.count_of(count, "card", "cards");
            format!("{cards} from your graveyard on top of your library in any order")
        }))
    }

    /// "Target opponent exiles a creature they control and their graveyard": the player
    /// chooses the creature as they carry out the exile.
    pub(super) fn chosen_and_graveyard_exiled(
        &mut self,
        choose: &Effect,
        exile: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player,
                among:
                    Objects::InZoneOf {
                        zone: crate::Zone::Battlefield,
                        players,
                        filter,
                    },
                optional: false,
                hidden: false,
                prompt,
            },
            &Effect::Exile(Objects::And(
                &Objects::Those,
                &Objects::InZoneOf {
                    zone: crate::Zone::Graveyard,
                    players: owner,
                    filter: crate::Filter::Any,
                },
            )),
        ) = (choose, exile)
        else {
            return None;
        };
        if player == Players::You || player != *players || player != *owner || prompt.most != 1 {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(player, ("exile", "exiles"), |c| {
            let kind = super::super::filters::Kind::Permanent;
            let creature = c.noun(filter, kind).indefinite(kind);
            format!("{creature} they control and their graveyard")
        }))
    }

    /// "Destroy all creatures and enchantments. Draw a card for each permanent destroyed
    /// this way", of the permanents the destruction just before destroyed.
    pub(super) fn drawn_for_destroyed(
        &mut self,
        previous: Option<&Effect>,
        draw: &Effect,
    ) -> Option<String> {
        use crate::characteristics::Types;
        let (
            Some(&Effect::Destroy {
                objects:
                    Objects::All {
                        filter: Filter::Types(types),
                        ..
                    },
                ..
            }),
            &Effect::Draw {
                player: Players::You,
                count: Amount::DestroyedThisWay,
            },
        ) = (previous, draw)
        else {
            return None;
        };
        let noun = match types {
            Types::CREATURE => "creature",
            Types::ARTIFACT => "artifact",
            Types::ENCHANTMENT => "enchantment",
            Types::LAND => "land",
            // Permanents of any of several types.
            _ => "permanent",
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = true;
        Some(self.clause(Players::You, ("draw", "draws"), |_| {
            format!("a card for each {noun} destroyed this way")
        }))
    }

    /// A run whose last instruction is "if you don't ... this way".
    pub(super) fn if_you_did_not(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.look_then_may_take(effects)
            .or_else(|| self.look_then_may_put(effects))
            .or_else(|| self.draw_if_or_else(effects))
            .or_else(|| self.take_one_or_else(effects))
            .or_else(|| self.unpaid_tap_out(effects))
    }

    /// "Put a land card from among them into your hand. If you can't, create a Treasure
    /// token." The choice is not optional, so a player who chose nothing couldn't (CR 609.3).
    fn take_one_or_else(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            first @ ..,
            choose @ Effect::Choose {
                optional: false, ..
            },
            act @ Effect::ReturnToHand(Objects::Those),
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut taken: Vec<Effect> = first.to_vec();
        taken.extend([*choose, *act]);
        let mut clauses = self.sequence(&taken);
        let mut otherwise = self.effect(then);
        super::prefix(&mut otherwise, "if you can't, ");
        clauses.extend(otherwise);
        Some(clauses)
    }

    /// "Draw a card if [condition]. If you don't draw a card this way, [instruction]."
    pub(super) fn draw_if_or_else(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::If {
                condition,
                then:
                    draw @ Effect::Draw {
                        player: Players::You,
                        count: Amount::Fixed(1),
                    },
                otherwise: None,
            },
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let condition = self.condition(*condition);
        let draw = self.effect(draw).join(" ");
        let mut clauses = vec![format!("{draw} if {condition}")];
        let mut otherwise = self.effect(then);
        super::prefix(&mut otherwise, "if you don't draw a card this way, ");
        clauses.extend(otherwise);
        Some(clauses)
    }

    /// "Discard up to two cards, then draw that many cards": up to a number allows none, which
    /// the text leaves to "up to".
    pub(super) fn discard_up_to_then_draw(
        &mut self,
        discard: &Effect,
        draw: &Effect,
    ) -> Option<String> {
        let (
            &Effect::DiscardUpTo {
                player: Players::You,
                count,
            },
            &Effect::Draw {
                player: Players::You,
                count: drawn,
            },
        ) = (discard, draw)
        else {
            return None;
        };
        let any_number = Self::discards_any_number(Players::You, count);
        let drawn = match drawn {
            Amount::ThatMany if count != Amount::Fixed(1) => "that many cards".to_owned(),
            Amount::Plus(n, &Amount::ThatMany) if any_number => {
                format!("that many cards plus {}", words::number(n))
            }
            _ => return None,
        };
        self.discarded = Some(true);
        self.those_named = None;
        self.plural = true;
        let discarded = if any_number {
            "any number of cards".to_owned()
        } else {
            format!("up to {}", self.count_of(count, "card", "cards"))
        };
        Some(format!("discard {discarded}, then draw {drawn}"))
    }

    /// A player chooses a card from their own hand to exile.
    pub(super) fn chosen_exile(&mut self, choose: &Effect, exile: &Effect) -> Option<String> {
        if let Effect::Keyword(exile) = exile {
            return self.chosen_exile_face_down(choose, exile);
        }
        let Effect::Choose {
            player,
            among:
                Objects::InZoneOf {
                    zone: crate::Zone::Hand,
                    players,
                    filter,
                },
            optional,
            hidden: false,
            ..
        } = choose
        else {
            return None;
        };
        if player != *players
            || !matches!(
                exile,
                Effect::Exile(Objects::Those) | Effect::ExileLinked(Objects::Those)
            )
        {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.may |= optional;
        Some(self.clause(*player, ("exile", "exiles"), |ctx| {
            let kind = super::super::filters::Kind::Card(Some(crate::Zone::Hand));
            let card = ctx.noun(*filter, kind).indefinite(kind);
            format!("{card} from {} hand", ctx.possessive(*player))
        }))
    }

    /// "Each opponent chooses a creature they control and exiles it": each chooses in turn,
    /// and the chosen are then exiled together (CR 101.4).
    pub(super) fn each_chooses_and_exiles(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            choices @ Effect::ForEachPlayer {
                effect:
                    Effect::Choose {
                        player: Players::ThatPlayer,
                        among:
                            Objects::InZoneOf {
                                zone: crate::Zone::Battlefield,
                                players: Players::ThatPlayer,
                                ..
                            },
                        optional: false,
                        ..
                    },
                ..
            },
            Effect::ExileLinked(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(choices);
        clauses.last_mut()?.push_str(" and exiles it");
        Some(clauses)
    }

    /// Each player chooses a permanent or none among those some players control, and all the
    /// chosen permanents are exiled: "Each player chooses up to one creature from among
    /// permanents your opponents control. Exile those permanents."
    pub(super) fn chosen_then_exiled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ForEachPlayer {
                players,
                starting_with_you,
                effect:
                    Effect::Choose {
                        player: Players::ThatPlayer,
                        among:
                            Objects::InZoneOf {
                                zone: crate::Zone::Battlefield,
                                players: whose,
                                filter,
                            },
                        optional: true,
                        hidden: false,
                        ..
                    },
            },
            Effect::Exile(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let kind = super::super::filters::Kind::Permanent;
        self.plural = true;
        let mut clauses = vec![
            self.clause(*players, ("choose", "chooses"), |ctx| {
                format!(
                    "up to one {} from among {}",
                    ctx.noun(*filter, kind).singular(kind),
                    ctx.noun(Filter::Whose(whose), kind).plural(kind)
                )
            }),
            "exile those permanents".to_owned(),
        ];
        if *starting_with_you {
            super::prefix(&mut clauses, "starting with you, ");
        }
        Some(clauses)
    }

    /// "Exile up to one noncreature, nonland card from that player's graveyard": you may choose
    /// a card there, and it is exiled.
    pub(super) fn up_to_one_exiled(&mut self, choose: &Effect, exile: &Effect) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among:
                    Objects::InZoneOf {
                        zone: zone @ crate::Zone::Graveyard,
                        players,
                        filter,
                    },
                optional,
                hidden: false,
                ..
            },
            Effect::Exile(Objects::Those),
        ) = (choose, exile)
        else {
            return None;
        };
        // "Exile a card from an opponent's graveyard": one of theirs, not one from each.
        let one_opponent = !optional && *players == Players::EachOpponent;
        if !optional && !one_opponent {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some(self.clause(Players::You, ("exile", "exiles"), |ctx| {
            let kind = super::super::filters::Kind::Card(None);
            let card = ctx.noun(filter, kind).singular(kind);
            let zone = super::super::filters::zone_name(zone);
            if one_opponent {
                return format!("a {card} from an opponent's {zone}");
            }
            let from = ctx.possessive(*players);
            format!("up to one {card} from {from} {zone}")
        }))
    }

    /// "Target opponent exiles a nontoken creature they control, then they exile a nonland card
    /// from their graveyard": a player chooses and exiles one object of theirs, then another
    /// (Azula, Cunning Usurper).
    pub(super) fn exiles_in_turn(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [choose, exile, then_choose, then_exile] = effects else {
            return None;
        };
        let (player, first) = Self::own_exile(choose, exile)?;
        let (same, second) = Self::own_exile(then_choose, then_exile)?;
        if player != same {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        let clause = self.clause(player, ("exile", "exiles"), |ctx| {
            let (first, second) = (ctx.one_of_theirs(first), ctx.one_of_theirs(second));
            format!("{first}, then they exile {second}")
        });
        Some(vec![clause])
    }

    /// The player who chooses one object of their own to exile, and what they choose among.
    fn own_exile(choose: &Effect, exile: &Effect) -> Option<(Players, Objects)> {
        let &Effect::Choose {
            player,
            among: among @ Objects::InZoneOf { players, .. },
            optional: false,
            hidden: false,
            ..
        } = choose
        else {
            return None;
        };
        (player == *players
            && matches!(
                exile,
                Effect::Exile(Objects::Those) | Effect::ExileLinked(Objects::Those)
            ))
        .then_some((player, among))
    }

    /// "A nontoken creature they control", "a nonland card from their graveyard".
    fn one_of_theirs(&mut self, among: Objects) -> String {
        let Objects::InZoneOf { zone, filter, .. } = among else {
            unreachable!("the objects of one player");
        };
        let kind = super::super::filters::Kind::of_zone(zone);
        let one = self.noun(filter, kind).indefinite(kind);
        if zone == crate::Zone::Battlefield {
            format!("{one} they control")
        } else {
            format!(
                "{one} from their {}",
                super::super::filters::zone_name(zone)
            )
        }
    }

    /// "Put a face-up exiled card they own into their graveyard": you choose the card among those
    /// one player owns in exile, and may choose none.
    pub(super) fn exiled_card_put_into_graveyard(
        &mut self,
        choose: &Effect,
        put: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Choose {
                player: Players::You,
                among:
                    Objects::Matching(
                        &Objects::CardsIn {
                            players: Players::Target(_),
                            zones: &[Zone::Exile],
                        },
                        filter,
                    ),
                optional: true,
                hidden: false,
                ..
            },
            Effect::PutIntoGraveyard(Objects::Those),
        ) = (choose, put)
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.may = true;
        Some(self.clause(Players::You, ("put", "puts"), |ctx| {
            let kind = Kind::Card(Some(Zone::Exile));
            if filter == Filter::HasAdventure {
                return "a card that has an Adventure that player owns from exile into that player's graveyard".to_owned();
            }
            let card = ctx.noun(filter, kind).indefinite(kind);
            let card = card.replacen(" card", " exiled card", 1);
            format!("{card} they own into their graveyard")
        }))
    }

    /// A player chooses a permanent they control, then sacrifices the chosen permanent.
    pub(super) fn chosen_sacrifice(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            Effect::ForEachPlayer {
                players,
                starting_with_you: false,
                effect:
                    Effect::Choose {
                        player: Players::ThatPlayer,
                        among:
                            Objects::InZoneOf {
                                zone: crate::Zone::Battlefield,
                                players: Players::ThatPlayer,
                                filter,
                            },
                        optional: false,
                        hidden: false,
                        ..
                    },
            },
            Effect::Sacrifice(Objects::Those),
        ] = effects
        else {
            return None;
        };
        let kind = super::super::filters::Kind::Permanent;
        self.plural = true;
        Some(self.clause(*players, ("sacrifice", "sacrifices"), |ctx| {
            format!(
                "{} of their choice",
                ctx.noun(*filter, kind).indefinite(kind)
            )
        }))
    }

    /// An instruction about a choice made earlier in the ability: the delayed ability that carries
    /// the object the instruction before left out ([`Ctx::others_but_chosen`]), or a draw for each
    /// card type among the cards several players chose to discard.
    pub(in crate::render) fn after_choosing(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        if let Effect::Delay {
            ability,
            object: Some(Objects::ExceptThose(&Objects::Other(&Objects::All { zone, filter }))),
            ..
        } = *effect
        {
            let kind = Kind::of_zone(zone);
            let chosen = format!("the chosen {}", self.noun(filter, kind).singular(kind));
            let saved = self.carried_left_out.replace(chosen);
            let clauses = self.delay(ability, None, None);
            self.carried_left_out = saved;
            return Some(clauses);
        }
        if let (Some(Effect::Discard { .. }), Effect::Draw { player, count }) = (previous, effect)
            && *count == Amount::CardTypesAmong(&Objects::Those)
        {
            // The players who discarded are not the one who draws, so the text says who does.
            self.state_you = true;
            let draw = self.clause(*player, ("draw", "draws"), |_| {
                "a card for each card type among cards discarded this way".to_owned()
            });
            self.state_you = false;
            return Some(vec![draw]);
        }
        None
    }

    /// "Creatures other than [this] and the chosen creature": every object that passes `filter` but
    /// the one the ability is on and the one just chosen.
    pub(in crate::render) fn others_but_chosen(&mut self, zone: Zone, filter: Filter) -> String {
        let kind = Kind::of_zone(zone);
        let noun = self.noun(filter, kind);
        let (all, one) = (noun.plural(kind), noun.singular(kind));
        format!("{all} other than {} and the chosen {one}", self.this)
    }

    /// The object a delayed trigger waits on: "that creature", or "the chosen creature" where the
    /// instruction before it left that creature out.
    pub(in crate::render) fn carried_subject(&mut self, filter: Filter) -> String {
        if let Some(chosen) = &self.carried_left_out {
            return chosen.clone();
        }
        let noun = self.noun(filter, Kind::Permanent);
        format!("that {}", noun.singular(Kind::Permanent))
    }

    /// "Each player sacrifices all other creatures they control."
    pub(in crate::render) fn each_sacrifices_others(&mut self, filter: Filter) -> String {
        let kind = Kind::Permanent;
        let noun = self.noun(filter, kind).plural(kind);
        format!("each player sacrifices all other {noun} they control")
    }

    /// "Each player returns all creature cards from their graveyard that weren't put there
    /// this way to the battlefield."
    pub(in crate::render) fn each_returns_the_rest(&mut self, filter: Filter) -> String {
        let kind = Kind::Card(None);
        let noun = self.noun(filter, kind).plural(kind);
        format!(
            "each player returns all {noun} from their graveyard that weren't put there this \
             way to the battlefield"
        )
    }
}

/// "Exile it from their graveyard with a stash counter on it", of the card a player discarded
/// if it is still in the graveyard, and the counter put on it.
pub(super) fn exiled_from_graveyard_with_counter(exile: &Effect, add: &Effect) -> Option<String> {
    let (
        &Effect::Exile(Objects::Matching(
            Objects::TriggeredOn,
            Filter::InZone(crate::Zone::Graveyard),
        )),
        &Effect::AddCounters {
            objects: Objects::Those,
            kind,
            count: Amount::Fixed(1),
        },
    ) = (exile, add)
    else {
        return None;
    };
    let counter = super::super::words::with_article(&format!("{} counter", kind.name()));
    Some(format!(
        "exile it from their graveyard with {counter} on it"
    ))
}
