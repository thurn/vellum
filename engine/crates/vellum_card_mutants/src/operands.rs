//! Neighbouring values shared by definitions and effects.
use super::{Neighbours, here, leak, record, roles, what};
use vellum_card::{
    CostPart, CounterKind, Effect, Filter, Objects, Players, Recipients, Replaced, SpecIx, Types,
    Zone,
};

mod amounts;
mod conditions;
mod effects;
mod libraries;
mod mana;
pub(super) use amounts::{amounts, amounts_matching, other_amounts};
pub(super) use conditions::conditions_matching;
pub(super) use effects::{instruction_players, objects_of, player_count, preparation};

/// The other players a card could have named: "you", "each opponent" and "each player" for
/// one another, and an object's owner for its controller and the reverse.
pub(super) fn players(player: Players) -> Neighbours<Players> {
    players_matching(player, &|_| true)
}

/// [`players`], keeping and counting only replacements accepted by `valid`.
pub(super) fn players_matching(
    player: Players,
    valid: &dyn Fn(Players) -> bool,
) -> Neighbours<Players> {
    here("Players", &player, other_players_matching(player, valid))
}

/// [`players_matching`], recording no site for `player` itself.
fn other_players_matching(player: Players, valid: &dyn Fn(Players) -> bool) -> Neighbours<Players> {
    let mut out: Neighbours<Players> = other_players(player)
        .into_iter()
        .filter(|(_, p)| valid(*p))
        .collect();
    match player {
        Players::ControllerOf(o) => {
            out.extend(
                objects_matching(o, &|changed| valid(Players::ControllerOf(changed)))
                    .into_iter()
                    .map(|(name, changed)| {
                        (
                            format!("controller of {name}"),
                            Players::ControllerOf(changed),
                        )
                    }),
            );
        }
        Players::OwnerOf(o) => {
            out.extend(
                objects_matching(o, &|changed| valid(Players::OwnerOf(changed)))
                    .into_iter()
                    .map(|(name, changed)| (format!("owner of {name}"), Players::OwnerOf(changed))),
            );
        }
        _ => {}
    }
    out
}

/// Each of `players` with its name.
fn named(players: impl IntoIterator<Item = Players>) -> Neighbours<Players> {
    (players.into_iter())
        .map(|p| (format!("Players::{p:?}"), p))
        .collect()
}

/// [`players`], recording no site.
fn other_players(player: Players) -> Neighbours<Players> {
    const SIMPLE: [Players; 3] = [Players::You, Players::EachOpponent, Players::EachPlayer];
    match player {
        Players::You | Players::EachOpponent | Players::EachPlayer => {
            named(SIMPLE.into_iter().filter(|&p| p != player))
        }
        Players::SubgameNonwinners
        | Players::ClashOpponent
        | Players::RightOfController
        | Players::OneOfChosen
        | Players::OtherChosen
        | Players::YouAndChosen
        | Players::Unable
        | Players::SacrificedThisWay
        | Players::LostLifeThisTurn
        | Players::TargetOrController(_)
        | Players::DamagedOpponents
        | Players::DamagedThisWay
        | Players::Unpaid
        | Players::WithNumber(_)
        | Players::DidntDiscard(_)
        | Players::DidntDiscardCount { .. } => named(SIMPLE),
        // Those who voted otherwise, and "you" or "the others" alone of "you and" the others.
        Players::VotingWithYou(with) => named([Players::VotingWithYou(!with), Players::You]),
        Players::YouAnd(others) => named([*others, Players::You]),
        // And whoever could not, the controller too.
        Players::OpponentsUnable => named(SIMPLE.into_iter().chain([Players::Unable])),
        // Every opponent, whether or not the source damaged them or they attacked.
        Players::DealtCombatDamageByThisThisTurn
        | Players::AttackedByThisTurn(_)
        | Players::OpponentsWhoAttackedYou
        | Players::OpponentsWho(_)
        | Players::OpponentsControllingMore(_) => {
            vec![("Players::EachOpponent".to_owned(), Players::EachOpponent)]
        }
        Players::ControllerOf(o) => vec![("Players::OwnerOf".to_owned(), Players::OwnerOf(o))],
        Players::OpponentsOfController(o) => vec![
            ("Players::ControllerOf".to_owned(), Players::ControllerOf(o)),
            ("Players::EachOpponent".to_owned(), Players::EachOpponent),
        ],
        Players::OwnerOf(o) => vec![("Players::ControllerOf".to_owned(), Players::ControllerOf(o))],
        // "Each player" for "target player": in a two-player game the other player acts too. "Each
        // opponent" is all "target opponent" can choose, and "you" may be whom a scenario targets.
        Players::Target(_) | Players::YouAndTarget(_) => {
            vec![("Players::EachPlayer".to_owned(), Players::EachPlayer)]
        }
        // In a two-player game no scenario could tell each opponent from the defending player.
        Players::ThatPlayer
        | Players::EachOther(_)
        | Players::Enchanted
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::LeastLife
        | Players::Who(..) => Vec::new(),
    }
}

/// Record the site only after selecting a replacement legal for this operand.
pub(super) fn alternative(who: Players, other: Players) -> Neighbours<Players> {
    here(
        "Players",
        &who,
        vec![(format!("Players::{other:?}"), other)],
    )
}

/// A damage or other effect may name a player identified during resolution. In a
/// two-player game the other player differs even when the named player is the controller.
pub(super) fn recipients(who: Players) -> Neighbours<Players> {
    recipients_matching(who, &|_| true)
}

/// [`recipients`], keeping and counting only replacements accepted by `valid`.
pub(super) fn recipients_matching(
    who: Players,
    valid: &dyn Fn(Players) -> bool,
) -> Neighbours<Players> {
    match who {
        Players::ThatPlayer
        | Players::Chosen
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Enchanted => {
            let other = Players::EachOther(leak(who));
            let found = if valid(other) {
                vec![(format!("Players::{other:?}"), other)]
            } else if valid(Players::You) {
                vec![("Players::You".to_owned(), Players::You)]
            } else {
                Vec::new()
            };
            here("Players", &who, found)
        }
        _ => players_matching(who, valid),
    }
}

/// Change only the players, even when the same target can also name a permanent.
pub(super) fn recipient_players(
    to: Recipients,
    alternatives: fn(Players) -> Neighbours<Players>,
) -> Neighbours<Recipients> {
    let (Recipients::Players(who) | Recipients::Both(who, _) | Recipients::PlayersWho(who, _)) = to
    else {
        return Vec::new();
    };
    alternatives(who)
        .into_iter()
        .map(|(name, player)| {
            let changed = match to {
                Recipients::Both(_, objects) => Recipients::Both(player, objects),
                Recipients::PlayersWho(_, condition) => Recipients::PlayersWho(player, condition),
                Recipients::Players(_)
                | Recipients::Permanents(_)
                | Recipients::AttackedBy(_)
                | Recipients::RandomOpponent
                | Recipients::TargetAndCreatures(_) => Recipients::Players(player),
            };
            (name, changed)
        })
        .collect()
}

/// Change whose event the ability replaces, keeping the rewrite and the other event tests.
pub(super) fn replacement_players(event: Replaced) -> Neighbours<Replaced> {
    fn changed(who: Players, build: impl Fn(Players) -> Replaced) -> Neighbours<Replaced> {
        chooser(who)
            .into_iter()
            .map(|(name, p)| (name, build(p)))
            .collect()
    }
    match event {
        Replaced::Draw(who, draws) => changed(who, |p| Replaced::Draw(p, draws)),
        Replaced::DrawOfAny(who) => changed(who, Replaced::DrawOfAny),
        Replaced::DamageTo(who) => changed(who, Replaced::DamageTo),
        Replaced::Mill(who) => changed(who, Replaced::Mill),
        Replaced::GainLife(who) => changed(who, Replaced::GainLife),
        Replaced::GainLifeByOwnSpellOrAbility => effects::any_gain(),
        Replaced::BeginExtraTurn(who) => changed(who, Replaced::BeginExtraTurn),
        Replaced::LoseLife(who) => changed(who, Replaced::LoseLife),
        Replaced::Proliferate(who) => changed(who, Replaced::Proliferate),
        Replaced::Surveil(who) => changed(who, Replaced::Surveil),
        Replaced::SearchLibrary(who) => changed(who, Replaced::SearchLibrary),
        Replaced::RollDie(who) => changed(who, Replaced::RollDie),
        Replaced::VillainousChoice(who) => changed(who, Replaced::VillainousChoice),
        Replaced::CoinFlips {
            players: who,
            first_each_turn,
        } => changed(who, |players| Replaced::CoinFlips {
            players,
            first_each_turn,
        })
        .into_iter()
        // "The first time ... each turn" read as every time.
        .chain(first_each_turn.then(|| {
            let every = Replaced::CoinFlips {
                players: who,
                first_each_turn: false,
            };
            ("every time".to_owned(), every)
        }))
        .collect(),
        Replaced::Tokens {
            players: who,
            first_each_turn,
            of,
        } => players(who)
            .into_iter()
            .map(|(name, players)| {
                let changed = Replaced::Tokens {
                    players,
                    first_each_turn,
                    of,
                };
                (name, changed)
            })
            // "The first time ... each turn" read as every time.
            .chain(first_each_turn.then(|| {
                let every = Replaced::Tokens {
                    players: who,
                    first_each_turn: false,
                    of,
                };
                ("every time".to_owned(), every)
            }))
            // "Creature tokens" read as tokens of any type.
            .chain(of.map(|_| {
                let any = Replaced::Tokens {
                    players: who,
                    first_each_turn,
                    of: None,
                };
                ("tokens of any type".to_owned(), any)
            }))
            .collect(),
        Replaced::TokensOfSubtype {
            players: who,
            subtype,
        } => changed(who, |players| Replaced::TokensOfSubtype {
            players,
            subtype,
        })
        .into_iter()
        // "Treasure tokens" read as tokens of any type.
        .chain([(
            "tokens of any subtype".to_owned(),
            Replaced::Tokens {
                players: who,
                first_each_turn: false,
                of: None,
            },
        )])
        .collect(),
        Replaced::Damage(matching) => matching
            .to
            .into_iter()
            .flat_map(|to| recipient_players(to, chooser))
            .map(|(name, to)| {
                let mut damage = *matching;
                damage.to = Some(to);
                (name, Replaced::Damage(leak(damage)))
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Candidate alternate choosers for `player`, recording no site.
fn other_chooser(player: Players) -> Neighbours<Players> {
    match player {
        Players::You => vec![("Players::EachOpponent".to_owned(), Players::EachOpponent)],
        // A card outside the battlefield often has no controller distinct from its owner.
        Players::EachOpponent
        | Players::Target(_)
        | Players::YouAndTarget(_)
        | Players::SubgameNonwinners
        | Players::ClashOpponent
        | Players::RightOfController
        | Players::OneOfChosen
        | Players::OtherChosen
        | Players::YouAndChosen
        | Players::Unable
        | Players::OpponentsUnable
        | Players::SacrificedThisWay
        | Players::LostLifeThisTurn
        | Players::TargetOrController(_)
        | Players::DamagedOpponents
        | Players::DamagedThisWay
        | Players::Unpaid
        | Players::DidntDiscard(_)
        | Players::DidntDiscardCount { .. }
        | Players::DealtCombatDamageByThisThisTurn
        | Players::AttackedByThisTurn(_)
        | Players::OpponentsWhoAttackedYou
        | Players::OpponentsWho(_)
        | Players::OpponentsControllingMore(_)
        | Players::ControllerOf(_)
        | Players::OpponentsOfController(_)
        | Players::OwnerOf(_) => vec![("Players::You".to_owned(), Players::You)],
        _ => other_players(player),
    }
}

/// Switch the player who acts, keeping and counting only replacements accepted by `valid`.
pub(super) fn chooser_matching(
    player: Players,
    valid: &dyn Fn(Players) -> bool,
) -> Neighbours<Players> {
    let mut found: Neighbours<Players> = other_chooser(player)
        .into_iter()
        .filter(|(_, p)| valid(*p))
        .collect();
    match player {
        Players::ControllerOf(o) => {
            found.extend(
                objects_matching(o, &|changed| valid(Players::ControllerOf(changed)))
                    .into_iter()
                    .map(|(name, changed)| {
                        (
                            format!("controller of {name}"),
                            Players::ControllerOf(changed),
                        )
                    }),
            );
        }
        Players::OwnerOf(o) => {
            found.extend(
                objects_matching(o, &|changed| valid(Players::OwnerOf(changed)))
                    .into_iter()
                    .map(|(name, changed)| (format!("owner of {name}"), Players::OwnerOf(changed))),
            );
        }
        _ => {}
    }
    here("Players", &player, found)
}

/// Switch the player who acts. Adding a second player can leave a mandatory choice
/// with its original chooser because `Run::one` takes the first in turn order.
pub(super) fn chooser(player: Players) -> Neighbours<Players> {
    chooser_matching(player, &|_| true)
}

/// Cast offers, libraries read until a match, and control of a returning permanent
/// reject plural players directly, so switching from `You` to `EachOpponent` wraps the
/// instruction in `Effect::ForEachPlayer` with `Players::ThatPlayer`.
pub(super) fn single_in(player: Players, build: impl Fn(Players) -> Effect) -> Neighbours<Effect> {
    let candidates: Neighbours<Effect> = if player == Players::You {
        vec![(
            "Players::EachOpponent".to_owned(),
            Effect::ForEachPlayer {
                players: Players::EachOpponent,
                starting_with_you: false,
                effect: leak(build(Players::ThatPlayer)),
            },
        )]
    } else {
        other_chooser(player)
            .into_iter()
            .map(|(name, p)| (name, build(p)))
            .collect()
    };
    let found: Neighbours<Effect> = candidates
        .into_iter()
        .filter(|(_, effect)| super::effects::accepted(*effect))
        .collect();
    here("Players", &player, found)
}

/// The objects a card could have named instead: the same zone with any filter, the cards of
/// the other players named as [`players`] names them, "this" and another target for a target,
/// and "enchanted" and a target for "this".
pub(super) fn objects(which: Objects) -> Neighbours<Objects> {
    here("Objects", &which, other_objects(which))
}

/// [`objects`], recording sites for its inner filters and players but none for `which`.
pub(super) fn other_objects(which: Objects) -> Neighbours<Objects> {
    other_objects_matching(which, &|_| true)
}

/// [`other_objects`], propagating `valid` to nested filters, players, amounts and objects.
fn other_objects_matching(which: Objects, valid: &dyn Fn(Objects) -> bool) -> Neighbours<Objects> {
    use super::targets::{Scope, filters_matching};
    match which {
        Objects::All { zone, filter } => {
            filters_matching(filter, Scope::for_zone(zone), &|filter| {
                valid(Objects::All { zone, filter })
            })
            .into_iter()
            .map(|(name, filter)| (name, Objects::All { zone, filter }))
            .collect()
        }
        Objects::Everywhere(filter) => filters_matching(filter, Scope::Card, &|filter| {
            valid(Objects::Everywhere(filter))
        })
        .into_iter()
        .map(|(name, filter)| (name, Objects::Everywhere(filter)))
        .collect(),
        Objects::InZoneOf {
            zone,
            players: who,
            filter,
        } => in_zone_of_matching(zone, who, filter, valid),
        // "A creature card from among them" with one part of its filter substituted.
        Objects::Matching(set, filter) => filters_matching(filter, Scope::Card, &|filter| {
            valid(Objects::Matching(set, filter))
        })
        .into_iter()
        .map(|(name, filter)| (name, Objects::Matching(set, filter)))
        .collect(),
        Objects::CardsIn {
            players: who,
            zones,
        } => recipients_matching(*who, &|p| {
            valid(Objects::CardsIn {
                players: leak(p),
                zones,
            })
        })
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
            out.retain(|&(_, changed)| valid(changed));
            out
        }
        // "Enchanted creature" for "this creature", and a target of the ability.
        Objects::This => {
            let mut out = vec![("Objects::AttachedTo".to_owned(), Objects::AttachedTo)];
            out.extend(other_targets(None));
            out.retain(|&(_, changed)| valid(changed));
            out
        }
        _ => sets(which, valid),
    }
}

fn in_zone_of_matching(
    zone: Zone,
    who: &'static Players,
    filter: Filter,
    valid: &dyn Fn(Objects) -> bool,
) -> Neighbours<Objects> {
    use super::targets::{Scope, filters_matching};
    let with_who = |p: Players| Objects::InZoneOf {
        zone,
        players: leak(p),
        filter,
    };
    // A card off the battlefield is controlled by its owner (CR 108.4a), so this card's
    // owner and its controller name the same zone.
    let same = zone != Zone::Battlefield
        && matches!(
            who,
            Players::OwnerOf(Objects::This) | Players::ControllerOf(Objects::This)
        );
    let others = if same {
        here("Players", who, Vec::new())
    } else if zone == Zone::Hand && matches!(who, Players::Target(_)) {
        // Looking at both hands need not reveal anything more to a viewer
        // who knows their own hand. Switch hands instead.
        let swapped = Players::EachOther(who);
        let found = valid(with_who(swapped))
            .then(|| (format!("Players::{swapped:?}"), swapped))
            .into_iter()
            .collect();
        here("Players", who, found)
    } else if zone == Zone::Battlefield
        && matches!(who, Players::ThatPlayer | Players::DefendingPlayer)
    {
        // In a loop over all players, swapping each for the other
        // still visits every battlefield. Use just the controller's.
        let found = valid(with_who(Players::You))
            .then(|| ("Players::You".to_owned(), Players::You))
            .into_iter()
            .collect();
        here("Players", who, found)
    } else {
        recipients_matching(*who, &|p| valid(with_who(p)))
    };
    let mut out: Neighbours<Objects> = others
        .into_iter()
        .map(|(name, p)| (name, with_who(p)))
        .collect();
    out.extend(
        filters_matching(filter, Scope::for_zone(zone), &|filter| {
            valid(Objects::InZoneOf {
                zone,
                players: who,
                filter,
            })
        })
        .into_iter()
        .map(|(name, filter)| {
            (
                name,
                Objects::InZoneOf {
                    zone,
                    players: who,
                    filter,
                },
            )
        }),
    );
    out
}

/// [`other_objects_matching`] for a set made of another set or of a player and an amount.
fn sets(which: Objects, valid: &dyn Fn(Objects) -> bool) -> Neighbours<Objects> {
    match which {
        // "Each creature" for "each other creature", and the set's own neighbours.
        // A single object is "other" than the source only when it is the source, which a card
        // that says "another" grants or gives what the source already has, as backup does.
        Objects::Other(inner) => {
            let mut out = if is_set(*inner) && valid(*inner) {
                vec![("not other".to_owned(), *inner)]
            } else {
                Vec::new()
            };
            out.extend(
                objects_matching(*inner, &|set| valid(Objects::Other(leak(set))))
                    .into_iter()
                    .map(|(name, set)| (name, Objects::Other(leak(set)))),
            );
            out
        }
        // The whole set, the objects the instruction before acted on included.
        Objects::ExceptThose(inner) => valid(*inner)
            .then(|| ("not except those".to_owned(), *inner))
            .into_iter()
            .collect(),
        // The permanents every player lost ruled out, not only these players'.
        Objects::ExceptThoseOf(inner, _) => valid(Objects::ExceptThose(inner))
            .then(|| {
                let every = Objects::ExceptThose(inner);
                ("except all of those".to_owned(), every)
            })
            .into_iter()
            .chain(valid(*inner).then(|| ("not except those".to_owned(), *inner)))
            .collect(),
        Objects::LibraryTop { .. }
        | Objects::LibraryBottom { .. }
        | Objects::AllButLibraryBottom { .. } => libraries::part_of_library(which, valid),
        Objects::DrawnThisTurn(who) => {
            recipients_matching(*who, &|p| valid(Objects::DrawnThisTurn(leak(p))))
                .into_iter()
                .map(|(name, p)| (name, Objects::DrawnThisTurn(leak(p))))
                .collect()
        }
        Objects::DiscardedBy(who) => {
            recipients_matching(*who, &|p| valid(Objects::DiscardedBy(leak(p))))
                .into_iter()
                .map(|(name, p)| (name, Objects::DiscardedBy(leak(p))))
                .collect()
        }
        Objects::RevealedBy(who) => {
            recipients_matching(*who, &|p| valid(Objects::RevealedBy(leak(p))))
                .into_iter()
                .map(|(name, p)| (name, Objects::RevealedBy(leak(p))))
                .collect()
        }
        _ => references(which)
            .into_iter()
            .filter(|&(_, changed)| valid(changed))
            .collect(),
    }
}

thread_local! {
    /// Whether the delayed ability whose neighbours are being made carries its own source.
    static CARRIES_SOURCE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with `carries` saying whether the ability being examined carries its own source.
pub(super) fn carrying_source<R>(carries: bool, f: impl FnOnce() -> R) -> R {
    let outer = CARRIES_SOURCE.replace(carries);
    let out = f();
    CARRIES_SOURCE.set(outer);
    out
}

thread_local! {
    /// Whether the ability being examined can be activated only from its card's owner's hand.
    static ONLY_FROM_HAND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with `only` saying whether the ability being examined works only in a hand.
pub(super) fn only_from_hand<R>(only: bool, f: impl FnOnce() -> R) -> R {
    let outer = ONLY_FROM_HAND.replace(only);
    let out = f();
    ONLY_FROM_HAND.set(outer);
    out
}

/// Whether the ability being examined can be activated only from its card's owner's hand.
pub(super) fn works_only_from_hand() -> bool {
    ONLY_FROM_HAND.get()
}

/// Substitute another reference for a single object or a previous result.
/// The enclosing instruction checks whether the replacement is in scope and
/// whether an earlier step moved it (see [`objects_in`]).
fn references(which: Objects) -> Neighbours<Objects> {
    let named = |o: Objects| (format!("Objects::{o:?}"), o);
    match which {
        Objects::Those | Objects::TriggeredOn | Objects::Each => {
            let mut out = vec![named(Objects::This)];
            out.extend(other_targets(None));
            // What the instruction before acted on is "those" too.
            let before = super::effects::before();
            if which == Objects::Those {
                out.retain(|&(_, o)| Some(o) != before);
                // After the source moves, the following instruction can use its
                // attachment instead of the object that just changed zones.
                if out.is_empty() {
                    out.push(named(Objects::AttachedTo));
                }
            }
            out
        }
        // What the last instruction acted on, and not what the destroying did.
        Objects::DestroyedBySpell
        | Objects::CounteredSources
        | Objects::SourcesToCounter
        | Objects::Tapped
        | Objects::Milled
        | Objects::VoteLeaders
        | Objects::Discarded
        | Objects::ExiledThisWay
        | Objects::ExiledForThisCost
        | Objects::PutIntoGraveyardThisWay
        | Objects::LastOfThose
        | Objects::LookedAt => {
            vec![named(Objects::Those)]
        }
        // If the ability carries its own source, naming the source changes
        // nothing. Name the object it is attached to instead.
        Objects::Carried | Objects::CarriedYouControl if CARRIES_SOURCE.get() => {
            vec![named(Objects::AttachedTo)]
        }
        Objects::AttachedTo | Objects::Carried | Objects::CarriedYouControl => {
            vec![named(Objects::This)]
        }
        Objects::CarriedPart(part) => vec![named(Objects::CarriedPart(part.other()))],
        // Without the zone test it is the same object until it moves again. Ask in another zone.
        Objects::TriggeredOnIn(zone) => {
            let other = if zone == Zone::Exile {
                Zone::Graveyard
            } else {
                Zone::Exile
            };
            vec![named(Objects::TriggeredOnIn(other))]
        }
        Objects::Paid(_) | Objects::Sacrificed => vec![named(Objects::This)],
        Objects::RevealedAsNamed => vec![named(Objects::RevealedBy(&Players::EachPlayer))],
        _ => Vec::new(),
    }
}

/// Whether `which` is a set read anew from what is in it, not one object named once.
fn is_set(which: Objects) -> bool {
    matches!(
        which,
        Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Matching(..)
    )
}

/// The neighbours of `which`, keeping and counting only those accepted by `valid`.
pub(super) fn objects_matching(
    which: Objects,
    valid: &dyn Fn(Objects) -> bool,
) -> Neighbours<Objects> {
    here("Objects", &which, validated_objects(which, valid))
}

/// The neighbours of the objects an instruction names, as `build` puts each in the instruction,
/// keeping and counting only those the definition check accepts ([`super::effects::accepted`]).
pub(super) fn objects_in(which: Objects, build: &dyn Fn(Objects) -> Effect) -> Neighbours<Objects> {
    here("Objects", &which, valid_objects(which, build))
}

/// Candidates before recording the site, for instructions that may also omit their operand.
pub(super) fn valid_objects(
    which: Objects,
    build: &dyn Fn(Objects) -> Effect,
) -> Neighbours<Objects> {
    validated_objects(which, &|changed| super::effects::accepted(build(changed)))
}

fn validated_objects(which: Objects, valid: &dyn Fn(Objects) -> bool) -> Neighbours<Objects> {
    let mut found = other_objects_matching(which, valid);
    if found.is_empty() && matches!(which, Objects::This | Objects::Target(_) | Objects::Those) {
        let fallback = Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        };
        if valid(fallback) {
            found.push(("all creatures".to_owned(), fallback));
        }
    }
    found
}

/// Each target of the ability whose neighbours are being made but `but`.
pub(super) fn other_targets(but: Option<SpecIx>) -> Neighbours<Objects> {
    (0..super::targets::targets().len())
        .filter_map(|i| u8::try_from(i).ok())
        .map(SpecIx::new)
        .filter(|&spec| Some(spec) != but)
        .map(|spec| (format!("Objects::Target({spec})"), Objects::Target(spec)))
        .collect()
}

/// The other counter kinds a card could have placed on an object: -1/-1 for +1/+1, +1/+1 for
/// any other counter kind.
pub(super) fn other_counters(kind: CounterKind) -> Neighbours<CounterKind> {
    let other = match kind {
        CounterKind::PlusOne => CounterKind::MinusOne,
        _ => CounterKind::PlusOne,
    };
    vec![(format!("CounterKind::{other:?}"), other)]
}

/// [`other_counters`], recording the placed-counter site.
pub(super) fn counters(kind: CounterKind) -> Neighbours<CounterKind> {
    // A time counter can be on a suspended card in exile. Use another kind
    // the counter table can hold there. A +1/+1 counter is permanent status.
    let found = if kind == CounterKind::Time {
        vec![("CounterKind::Charge".to_owned(), CounterKind::Charge)]
    } else {
        other_counters(kind)
    };
    here("CounterKind", &kind, found)
}

/// The other counter kinds a card could have placed on a player: energy for poison, poison for
/// any other player counter kind.
pub(super) fn other_player_counters(kind: CounterKind) -> Neighbours<CounterKind> {
    let other = match kind {
        CounterKind::Poison => CounterKind::Energy,
        _ => CounterKind::Poison,
    };
    vec![(format!("CounterKind::{other:?}"), other)]
}

/// [`other_player_counters`], recording the placed-counter site.
pub(super) fn player_counters(kind: CounterKind) -> Neighbours<CounterKind> {
    here("CounterKind", &kind, other_player_counters(kind))
}

/// Records the site of a player fixed by a mana ability or instruction that has no legal
/// two-player neighbour, accounting for one occurrence without exempting the variant.
pub(super) fn fixed_player(player: Players) {
    let node = super::current_node();
    record(
        &node,
        || what("Players", &player),
        roles::Coverage::FixedPlayer,
    );
}

/// Records the site of a cost part that reveals the card whose ability is activated, which the
/// activation does without it.
pub(super) fn revealed_anyway(part: CostPart) {
    let node = super::current_node();
    record(
        &node,
        || what("CostPart", &part),
        roles::Coverage::RevealedAnyway,
    );
}

/// Records the site of an object reference fixed by a rule or repeat-reveal loop that has no
/// legal neighbour, accounting for one occurrence without exempting the variant.
pub(super) fn fixed_object(which: Objects) {
    let node = super::current_node();
    record(
        &node,
        || what("Objects", &which),
        roles::Coverage::FixedObject,
    );
}

/// Records the site of a placeholder player field that the rules engine ignores in this form
/// (such as a non-`PlayerChooses` `Effect::Repeat`), accounting for one occurrence.
pub(super) fn unused_player(player: Players) {
    let node = super::current_node();
    record(
        &node,
        || what("Players", &player),
        roles::Coverage::UnusedPlayer,
    );
}

/// Records the site of a counter kind that an instruction or rewrite fixes by rule (such as
/// fabricate's or adapt's +1/+1 counters), with no `CounterKind` field to change.
pub(super) fn fixed_counter(kind: CounterKind) {
    let node = super::current_node();
    record(
        &node,
        || what("CounterKind", &kind),
        roles::Coverage::FixedCounter,
    );
}

/// The other zones a card could have put a card into.
pub(super) fn zones(zone: Zone) -> Neighbours<Zone> {
    [Zone::Hand, Zone::Library, Zone::Graveyard, Zone::Exile]
        .into_iter()
        .filter(|&z| z != zone)
        .map(|z| (format!("Zone::{z:?}"), z))
        .collect()
}
