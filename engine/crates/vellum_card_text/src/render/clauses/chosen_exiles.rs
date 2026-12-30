//! Clauses written from a choice of cards or permanents and the instruction that exiles, discards or
//! puts into a graveyard the ones chosen.

use super::super::filters::Kind;
use super::super::{Ctx, words};
use crate::Zone;
use crate::effect::{Amount, Effect, Objects, Players};
use crate::filter::Filter;

impl Ctx {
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
}
