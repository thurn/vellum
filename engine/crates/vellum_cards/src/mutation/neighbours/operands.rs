//! Neighbouring values shared by definitions and effects.
use super::{Kind, Neighbours, here, leak, record, roles, what};
use vellum_card::{
    Amount, CounterKind, Effect, Filter, Objects, Players, Recipients, Replaced, SpecIx, Types,
    Zone,
};

mod amounts;
mod conditions;
pub(super) use amounts::{amounts, amounts_matching, other_amounts};
pub(super) use conditions::conditions_matching;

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
    match who {
        Players::ThatPlayer
        | Players::Chosen
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Enchanted => alternative(who, Players::EachOther(leak(who))),
        _ => players(who),
    }
}

/// Change only the players, even when the same target can also name a permanent.
pub(super) fn recipient_players(
    to: Recipients,
    alternatives: fn(Players) -> Neighbours<Players>,
) -> Neighbours<Recipients> {
    let who = match to {
        Recipients::Players(who) | Recipients::Both(who, _) => who,
        Recipients::Permanents(_) => return Vec::new(),
    };
    alternatives(who)
        .into_iter()
        .map(|(name, player)| {
            let changed = if let Recipients::Both(_, objects) = to {
                Recipients::Both(player, objects)
            } else {
                Recipients::Players(player)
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
        Replaced::Tokens { players: who } => players(who)
            .into_iter()
            .map(|(name, players)| (name, Replaced::Tokens { players }))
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
        | Players::SubgameNonwinners
        | Players::ControllerOf(_)
        | Players::OwnerOf(_) => vec![("Players::You".to_owned(), Players::You)],
        _ => other_players(player),
    }
}

/// Switch the player who acts, keeping and counting only replacements accepted by `valid`.
pub(super) fn chooser_matching(
    player: Players,
    valid: &dyn Fn(Players) -> bool,
) -> Neighbours<Players> {
    let found: Neighbours<Players> = other_chooser(player)
        .into_iter()
        .filter(|(_, p)| valid(*p))
        .collect();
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
    use super::targets::{Scope, filters_in};
    match which {
        Objects::All { zone, filter } => filters_in(filter, Scope::for_zone(zone))
            .into_iter()
            .map(|(name, filter)| (name, Objects::All { zone, filter }))
            .collect(),
        Objects::Everywhere(filter) => filters_in(filter, Scope::Card)
            .into_iter()
            .map(|(name, filter)| (name, Objects::Everywhere(filter)))
            .collect(),
        Objects::InZoneOf {
            zone,
            players: who,
            filter,
        } => {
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
                alternative(*who, Players::EachOther(who))
            } else if zone == Zone::Battlefield && *who == Players::ThatPlayer {
                // In a loop over all players, swapping each for the other
                // still visits every battlefield. Use just the controller's.
                alternative(*who, Players::You)
            } else {
                players(*who)
            };
            let mut out: Neighbours<Objects> = others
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
            out.extend(filters_in(filter, Scope::for_zone(zone)).into_iter().map(
                |(name, filter)| {
                    (
                        name,
                        Objects::InZoneOf {
                            zone,
                            players: who,
                            filter,
                        },
                    )
                },
            ));
            out
        }
        // "A creature card from among them" with one part of its filter substituted.
        Objects::Matching(set, filter) => filters_in(filter, Scope::Card)
            .into_iter()
            .map(|(name, filter)| (name, Objects::Matching(set, filter)))
            .collect(),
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
        _ => sets(which),
    }
}

/// [`other_objects`] for a set made of another set or of a player and an amount.
fn sets(which: Objects) -> Neighbours<Objects> {
    match which {
        // "Each creature" for "each other creature", and the set's own neighbours.
        // A single object is "other" than the source only when it is the source, which a card
        // that says "another" grants or gives what the source already has, as backup does.
        Objects::Other(inner) => {
            let mut out = if is_set(*inner) {
                vec![("not other".to_owned(), *inner)]
            } else {
                Vec::new()
            };
            out.extend(
                objects(*inner)
                    .into_iter()
                    .map(|(name, set)| (name, Objects::Other(leak(set)))),
            );
            out
        }
        // The whole set, the objects the instruction before acted on included.
        Objects::ExceptThose(inner) => vec![("not except those".to_owned(), *inner)],
        Objects::LibraryTop {
            players: who,
            count,
        } => {
            let mut out: Neighbours<Objects> = players(*who)
                .into_iter()
                .map(|(name, p)| {
                    (
                        name,
                        Objects::LibraryTop {
                            players: leak(p),
                            count,
                        },
                    )
                })
                .collect();
            out.extend(amounts(*count).into_iter().map(|(name, count)| {
                (
                    name,
                    Objects::LibraryTop {
                        players: who,
                        count: leak(count),
                    },
                )
            }));
            out
        }
        Objects::DrawnThisTurn(who) => players(*who)
            .into_iter()
            .map(|(name, p)| (name, Objects::DrawnThisTurn(leak(p))))
            .collect(),
        _ => references(which),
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
        Objects::LastOfThose => vec![named(Objects::Those)],
        // If the ability carries its own source, naming the source changes
        // nothing. Name the object it is attached to instead.
        Objects::Carried | Objects::CarriedYouControl if CARRIES_SOURCE.get() => {
            vec![named(Objects::AttachedTo)]
        }
        Objects::AttachedTo | Objects::Carried | Objects::CarriedYouControl => {
            vec![named(Objects::This)]
        }
        // Dropping the zone test would still find the same object until it
        // moves again. Ask for it in a different zone instead.
        Objects::TriggeredOnIn(zone) => {
            let other = if zone == Zone::Exile {
                Zone::Graveyard
            } else {
                Zone::Exile
            };
            vec![named(Objects::TriggeredOnIn(other))]
        }
        Objects::Paid(_) => vec![named(Objects::This)],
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
    let mut found = other_objects(which);
    found.retain(|&(_, changed)| valid(changed));
    if found.is_empty() && matches!(which, Objects::This | Objects::Target(_)) {
        let fallback = Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        };
        if valid(fallback) {
            found.push(("all creatures".to_owned(), fallback));
        }
    }
    here("Objects", &which, found)
}

/// The neighbours of the objects an instruction names, as `build` puts each in the
/// instruction, keeping and counting only those the definition check accepts
/// ([`super::effects::accepted`]).
pub(super) fn objects_in(which: Objects, build: &dyn Fn(Objects) -> Effect) -> Neighbours<Objects> {
    here("Objects", &which, valid_objects(which, build))
}

/// Candidates before recording the site, for instructions that may also omit their operand.
pub(super) fn valid_objects(
    which: Objects,
    build: &dyn Fn(Objects) -> Effect,
) -> Neighbours<Objects> {
    let mut found = other_objects(which);
    found.retain(|&(_, changed)| super::effects::accepted(build(changed)));
    if found.is_empty() && matches!(which, Objects::This | Objects::Target(_)) {
        let fallback = Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        };
        if super::effects::accepted(build(fallback)) {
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

/// Instructions whose other operands are mutated separately. A search of several zones
/// names both the person searching and the owner of the zones, even when they are the same.
pub(super) fn instruction_players(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    fn actor(effect: &mut Effect) -> Option<&mut Players> {
        match effect {
            Effect::Unless { player, .. }
            | Effect::Choose { player, .. }
            | Effect::ChooseValue { player, .. }
            | Effect::ChooseCards { player, .. }
            | Effect::Search { player, .. }
            | Effect::SearchZones {
                searcher: player, ..
            }
            | Effect::Fateseal { player, .. }
            | Effect::ExileUntil { player, .. }
            | Effect::RevealUntil { player, .. }
            | Effect::CreateCopies { player, .. }
            | Effect::PermitCast { player, .. }
            | Effect::MayCast { player, .. }
            | Effect::UntapUpTo { player, .. }
            | Effect::GetEmblem { player, .. } => Some(player),
            _ => None,
        }
    }

    if let Effect::SearchZones { owner, .. } = effect {
        for (name, other) in chooser(*owner) {
            let mut changed = effect;
            if let Effect::SearchZones { owner, .. } = &mut changed {
                *owner = leak(other);
            }
            add(Kind::EffectPlayers, format!("owner {name}"), changed);
        }
    }

    let mut changed = effect;
    let Some(&mut who) = actor(&mut changed) else {
        return;
    };
    let build = |player| {
        let mut changed = effect;
        *actor(&mut changed).expect("same instruction") = player;
        changed
    };
    if matches!(
        effect,
        Effect::MayCast { .. } | Effect::ExileUntil { .. } | Effect::RevealUntil { .. }
    ) {
        for (name, wrapped) in single_in(who, build) {
            add(Kind::EffectPlayers, name, wrapped);
        }
        return;
    }
    let alternatives = match effect {
        // The source's controller replaces the usual "you" alternative.
        // This also tests which object supplies the controller.
        _ if let Players::ControllerOf(target @ Objects::Target(_)) = who => {
            here("Players", &who, controllers(target, &build))
        }
        Effect::Choose {
            player: Players::ThatPlayer,
            among:
                Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    ..
                },
            ..
        } => recipients(who),
        _ => chooser(who),
    };
    for (name, other) in alternatives {
        add(Kind::EffectPlayers, name, build(other));
    }
}

/// Change only the object whose controller acts, keeping the controller relation.
fn controllers(target: Objects, build: &dyn Fn(Players) -> Effect) -> Neighbours<Players> {
    objects_in(target, &|o| build(Players::ControllerOf(o)))
        .into_iter()
        .map(|(name, o)| (format!("controller of {name}"), Players::ControllerOf(o)))
        .collect()
}

/// The neighbours of an instruction of a player and an amount.
pub(super) fn player_count(
    player: Players,
    count: Amount,
    build: impl Fn(Players, Amount) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let mut others = recipients(player);
    if let Players::ControllerOf(target @ Objects::Target(_)) = player {
        others.extend(controllers(target, &|p| build(p, count)));
    }
    for (name, player) in others {
        add(Kind::EffectPlayers, name, build(player, count));
    }
    let counts = if count == Amount::X {
        // Announcing the same X still creates one more token or looks at one more card.
        here(
            "Amount",
            &count,
            vec![("X plus one".to_owned(), Amount::Plus(1, &Amount::X))],
        )
    } else {
        amounts_matching(count, &|n| super::effects::accepted(build(player, n)))
    };
    for (name, count) in counts {
        add(Kind::Amount, name, build(player, count));
    }
}

/// Neighbours of an instruction whose operand names objects.
pub(super) fn objects_of(
    which: Objects,
    build: impl Fn(Objects) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, which) in objects_in(which, &build) {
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
