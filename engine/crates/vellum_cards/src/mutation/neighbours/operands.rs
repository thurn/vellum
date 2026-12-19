//! Neighbouring values shared by definitions and effects.
use super::{Kind, Neighbours, here, leak, noted};
use vellum_card::{
    Amount, Condition, CounterKind, Effect, Filter, Objects, Players, Span, SpecIx, Stat, Tally,
    Zone,
};

/// The other players a card could have named: "you", "each opponent" and "each player" for
/// one another, and an object's owner for its controller and the reverse.
pub(super) fn players(player: Players) -> Neighbours<Players> {
    here("Players", &player, other_players(player))
}

/// [`players`], recording no site.
fn other_players(player: Players) -> Neighbours<Players> {
    const SIMPLE: [Players; 3] = [Players::You, Players::EachOpponent, Players::EachPlayer];
    match player {
        Players::You | Players::EachOpponent | Players::EachPlayer => SIMPLE
            .into_iter()
            .filter(|&p| p != player)
            .map(|p| (format!("Players::{p:?}"), p))
            .collect(),
        Players::SubgameNonwinners => SIMPLE
            .into_iter()
            .map(|p| (format!("Players::{p:?}"), p))
            .collect(),
        Players::ControllerOf(o) => vec![("Players::OwnerOf".to_owned(), Players::OwnerOf(o))],
        Players::OwnerOf(o) => vec![("Players::ControllerOf".to_owned(), Players::ControllerOf(o))],
        // "Each player" for "target player": in a two-player game the other player acts too,
        // whichever one a scenario targets. "Each opponent" is the only player "target
        // opponent" can choose, and "you" is no other player where the scenario targets you.
        Players::Target(_) => vec![("Players::EachPlayer".to_owned(), Players::EachPlayer)],
        // In a two-player game each opponent is the defending player, so that neighbour
        // would be a mutant no scenario could tell from the card.
        Players::ThatPlayer
        | Players::EachOther(_)
        | Players::Enchanted
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife => Vec::new(),
    }
}

/// The other player a card could have named for one who makes a choice: "you" for "an
/// opponent" and the reverse. "Each player" is no value of such a field, which asks one
/// player; the engine asks the first of them in turn order (`Run::one` in `vellum_rules`), and
/// a card in which each player chooses says so with `Effect::ForEachPlayer`.
pub(super) fn chooser(player: Players) -> Neighbours<Players> {
    let found = match player {
        Players::You => vec![("Players::EachOpponent".to_owned(), Players::EachOpponent)],
        Players::EachOpponent => vec![("Players::You".to_owned(), Players::You)],
        _ => other_players(player),
    };
    here("Players", &player, found)
}

/// A comparison of a turn tally ([`Amount::Tally`]) with the tally of the other span, life
/// gained for life lost and the reverse, and "you" for "each player" and the reverse: what a
/// card that asks "if you gained life this turn" could have asked instead.
pub(super) fn tallies(condition: Condition) -> Neighbours<Condition> {
    let Condition::Compare(Amount::Tally(players, tally, span), comparison, right) = condition
    else {
        return Vec::new();
    };
    let compare = |players, tally, span| {
        Condition::Compare(Amount::Tally(players, tally, span), comparison, right)
    };
    let mut out = Vec::new();
    let span_neighbour = match span {
        Span::ThisTurn => Some(Span::LastTurn),
        Span::LastTurn => Some(Span::ThisTurn),
        Span::ThisGame => None,
    };
    if let Some(other) = span_neighbour.filter(|&other| tally.kept_for(other)) {
        out.push((format!("Span::{other:?}"), compare(players, tally, other)));
    }
    let tally_neighbour = match tally {
        Tally::LifeGained => Some(Tally::LifeLost),
        Tally::LifeLost => Some(Tally::LifeGained),
        _ => None,
    };
    if let Some(other) = tally_neighbour {
        out.push((format!("Tally::{other:?}"), compare(players, other, span)));
    }
    let players_neighbour = match players {
        Players::You => Some(Players::EachPlayer),
        Players::EachPlayer => Some(Players::You),
        _ => None,
    };
    if let Some(other) = players_neighbour {
        out.push((format!("Players::{other:?}"), compare(other, tally, span)));
    }
    out
}

/// An amount one higher and one lower.
pub(super) fn amounts(amount: Amount) -> Neighbours<Amount> {
    here("Amount", &amount, other_amounts(amount))
}

/// [`amounts`], recording no site.
fn other_amounts(amount: Amount) -> Neighbours<Amount> {
    match amount {
        Amount::Fixed(n) => {
            // "Any number" is `u8::MAX`. It has no neighbours: a game with 254 copies of one card
            // to find cannot be played, so one lower would be a mutant no scenario can kill.
            if n == u8::MAX {
                return Vec::new();
            }
            let mut out = vec![(format!("Amount::Fixed({})", n + 1), Amount::Fixed(n + 1))];
            if n > 0 {
                out.push((format!("Amount::Fixed({})", n - 1), Amount::Fixed(n - 1)));
            }
            out
        }
        Amount::Times(n, of) => {
            let mut out = vec![(format!("times {}", n + 1), Amount::Times(n + 1, of))];
            if n > 1 {
                out.push((format!("times {}", n - 1), Amount::Times(n - 1, of)));
            }
            out
        }
        Amount::Plus(n, of) => {
            let mut out = vec![(format!("plus {}", n + 1), Amount::Plus(n + 1, of))];
            if n > 0 {
                out.push((format!("plus {}", n - 1), Amount::Plus(n - 1, of)));
            }
            out
        }
        Amount::Half { of, round_up } => vec![(
            if round_up { "round down" } else { "round up" }.to_owned(),
            Amount::Half {
                of,
                round_up: !round_up,
            },
        )],
        // "Different powers among them" counted as "the number of them", and the same for
        // names.
        Amount::Distinct(vellum_card::Quality::Power, objects) => {
            vec![("count, not powers".to_owned(), Amount::Count(objects))]
        }
        Amount::Distinct(vellum_card::Quality::Name, objects) => {
            vec![("count, not names".to_owned(), Amount::Count(objects))]
        }
        // Domain's basic land types counted as card types.
        Amount::Distinct(vellum_card::Quality::BasicLandType, objects) => vec![(
            "card types, not basic land types".to_owned(),
            Amount::Distinct(vellum_card::Quality::CardType, objects),
        )],
        // The greatest of one number read as the greatest of another.
        Amount::Greatest(stat, objects) => [Stat::Power, Stat::Toughness, Stat::ManaValue]
            .into_iter()
            .filter(|&other| other != stat)
            .map(|other| {
                (
                    format!("greatest {other:?}"),
                    Amount::Greatest(other, objects),
                )
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The objects a card could have named instead: the same zone with any filter, the cards of
/// the other players named as [`players`] names them, "this" and another target for a target,
/// and "enchanted" and a target for "this".
pub(super) fn objects(which: Objects) -> Neighbours<Objects> {
    here("Objects", &which, other_objects(which))
}

/// [`objects`], recording a site for the filter it widens but none for `which`.
pub(super) fn other_objects(which: Objects) -> Neighbours<Objects> {
    if let Objects::All { filter, .. }
    | Objects::InZoneOf { filter, .. }
    | Objects::Matching(_, filter) = which
    {
        noted("Filter", &filter, usize::from(filter != Filter::Any));
    }
    let any = "filter Filter::Any".to_owned();
    match which {
        Objects::All { zone, filter } if filter != Filter::Any => {
            vec![(
                any,
                Objects::All {
                    zone,
                    filter: Filter::Any,
                },
            )]
        }
        Objects::InZoneOf {
            zone,
            players: who,
            filter,
        } => {
            let mut out: Neighbours<Objects> = players(*who)
                .into_iter()
                .map(|(name, p)| {
                    (
                        name,
                        Objects::InZoneOf {
                            zone,
                            players: leak(p),
                            filter,
                        },
                    )
                })
                .collect();
            if filter != Filter::Any {
                out.push((
                    any,
                    Objects::InZoneOf {
                        zone,
                        players: who,
                        filter: Filter::Any,
                    },
                ));
            }
            out
        }
        // "A creature card from among them" with no filter: any of them.
        Objects::Matching(set, filter) if filter != Filter::Any => {
            vec![(any, Objects::Matching(set, Filter::Any))]
        }
        Objects::CardsIn {
            players: who,
            zones,
        } => players(*who)
            .into_iter()
            .map(|(name, p)| {
                (
                    name,
                    Objects::CardsIn {
                        players: leak(p),
                        zones,
                    },
                )
            })
            .collect(),
        // "This creature" for "target creature", and another of the ability's targets.
        Objects::Target(spec) => {
            let mut out = vec![("Objects::This".to_owned(), Objects::This)];
            out.extend(other_targets(Some(spec)));
            out
        }
        // "Enchanted creature" for "this creature", and a target of the ability.
        Objects::This => {
            let mut out = vec![("Objects::AttachedTo".to_owned(), Objects::AttachedTo)];
            out.extend(other_targets(None));
            out
        }
        _ => Vec::new(),
    }
}

/// Each target of the ability whose neighbours are being made but `but`.
fn other_targets(but: Option<SpecIx>) -> Neighbours<Objects> {
    (0..super::targets::targets().len())
        .filter_map(|i| u8::try_from(i).ok())
        .map(SpecIx::new)
        .filter(|&spec| Some(spec) != but)
        .map(|spec| (format!("Objects::Target({spec})"), Objects::Target(spec)))
        .collect()
}

/// The other counter kinds a card could have placed: -1/-1 for +1/+1 and the reverse. A counter
/// of another kind has no neighbour yet, so its site is one [`super::unmutated`] reports.
pub(super) fn counters(kind: CounterKind) -> Neighbours<CounterKind> {
    let found = match kind {
        CounterKind::PlusOne => vec![("CounterKind::MinusOne".to_owned(), CounterKind::MinusOne)],
        CounterKind::MinusOne => vec![("CounterKind::PlusOne".to_owned(), CounterKind::PlusOne)],
        _ => Vec::new(),
    };
    here("CounterKind", &kind, found)
}

/// Records the site of a counter kind that an instruction places but no card names, such as
/// adapt's +1/+1 counters: it has no neighbour, as the instruction fixes it.
pub(super) fn fixed_counter(kind: CounterKind) {
    here::<CounterKind, _>("CounterKind", &kind, Vec::new());
}

/// The other zones a card could have put a card into.
pub(super) fn zones(zone: Zone) -> Neighbours<Zone> {
    [Zone::Hand, Zone::Library, Zone::Graveyard, Zone::Exile]
        .into_iter()
        .filter(|&z| z != zone)
        .map(|z| (format!("Zone::{z:?}"), z))
        .collect()
}

/// The neighbours of an instruction of a player and an amount.
pub(super) fn player_count(
    player: Players,
    count: Amount,
    build: impl Fn(Players, Amount) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, player) in players(player) {
        add(Kind::EffectPlayers, name, build(player, count));
    }
    for (name, count) in amounts(count) {
        add(Kind::Amount, name, build(player, count));
    }
}

/// Neighbours of an instruction whose operand names objects.
pub(super) fn objects_of(
    which: Objects,
    build: impl Fn(Objects) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, which) in objects(which) {
        add(Kind::EffectObjects, name, build(which));
    }
}

/// Changes either the objects designated or whether they become prepared.
pub(super) fn preparation(
    objects: Objects,
    prepared: bool,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::EffectCondition,
        "opposite designation".to_owned(),
        Effect::SetPrepared {
            objects,
            prepared: !prepared,
        },
    );
    objects_of(
        objects,
        |objects| Effect::SetPrepared { objects, prepared },
        add,
    );
}
