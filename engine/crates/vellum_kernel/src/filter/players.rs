//! Which players a [`Players`] names outside a resolution, and whose an object is.
//!
//! Implements: CR 102.2

use vellum_card::{
    Behavior, CardDef, ChosenKind, DamageMatch, Effect, Filter, Governed, LayerSpec, Modification,
    Node, Objects, Players, Protection, Replaced, Replacement, Rewrite, Zone,
};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::player_set::PlayerSet;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Whether the engine reads `players` where no spell or ability is resolving: in a filter, a
/// trigger or a rule a static ability changes. It reads "you", "each opponent" and "each
/// player", which a player and the reader's controller settle. The rest need a resolution
/// (a target, "that player") or an object to ask (its controller, its owner), and are read by
/// the interpreter alone; a game's card table is built only from cards that say none of them
/// here ([`crate::table::TableError::Players`], [`crate::listener::Unmatched::Whose`]).
#[inline]
pub const fn reads(players: &Players) -> bool {
    matches!(
        players,
        Players::You
            | Players::EachOpponent
            | Players::EachPlayer
            | Players::EachTeammate
            | Players::YouAnd(Players::EachTeammate)
    )
}

/// Whether the player who controls the object in `slot` owns it ([`Filter::OwnedByController`]; see
/// CR 108.3: "The owner of a card in the game is the player who started the game with it in their
/// deck."). Only a permanent or a spell has a controller to compare, and an object with no owner
/// counts as owned.
#[cold]
#[inline(never)]
pub(super) fn owned_by_controller<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    let o = s.object(slot);
    let controller = if o.on_battlefield() {
        s.derived(slot).controller
    } else if o.zone == Zone::Stack {
        o.base_controller
    } else {
        return true;
    };
    o.owner.is_none_or(|owner| owner == controller)
}

/// Whether one of `players` owns the object in `slot`, or shares the zone it is in.
#[inline]
pub(super) fn owned<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    players: &Players,
    you: Seat,
    x: u32,
) -> bool {
    let owner = s.object(slot).owner;
    owner.is_some_and(|owner| is_for_x(s, players, owner, you, x))
        || (s.zones.mask == 0 && owned_by_all(s, slot, players, you, x))
}

/// Whether `players` owns the object in `slot` in a game whose players share a library and a
/// graveyard: a card there is each player's. Out of line, so the per-player tests of
/// [`Filter::Owned`] and [`Filter::Whose`] stay as small as they were.
#[cold]
#[inline(never)]
pub(super) fn owned_by_all<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    players: &Players,
    you: Seat,
    x: u32,
) -> bool {
    crate::state::is_shared(s.object(slot).zone)
        && s.seated().any(|p| is_for_x(s, players, p, you, x))
}

/// [`State::is_for`] for a filter's [`Filter::Whose`] or [`Filter::Owned`], which also reads
/// [`Players::Chosen`] against the chosen player's seat passed as `x`
/// ([`crate::chosen::ChosenValue::x`]), [`Players::Enchanted`] against that of the player the
/// filter's source enchants ([`enchanted_as_x`]), and [`Players::DefendingPlayer`] and
/// [`Players::ThatPlayer`] against the seat of the player a triggered ability carries, plus one.
#[inline]
pub(super) fn is_for_x<L: Layout>(
    s: &State<L>,
    players: &Players,
    player: Seat,
    you: Seat,
    x: u32,
) -> bool {
    if let Players::Chosen | Players::DefendingPlayer | Players::ThatPlayer | Players::Enchanted =
        players
    {
        x.checked_sub(1)
            .is_some_and(|seat| u32::from(player.get()) == seat)
    } else {
        s.is_for(players, player, you)
    }
}

/// Whether the permanent or spell in `slot` is controlled by the player seated beside one of the
/// players `of` names ([`Players::NextSeated`]). Who sits there is read anew each time, so a target
/// chosen by it is checked against the players still in the game as its spell resolves (see
/// CR 608.2b). A card in another zone has no controller.
#[cold]
#[inline(never)]
pub(super) fn is_seated_beside<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    (of, left): (&Players, bool),
    you: Seat,
    x: u32,
) -> bool {
    let o = s.object(slot);
    if !o.on_battlefield() && o.zone != Zone::Stack {
        return false;
    }
    let controller = s.controller(slot);
    (s.players().in_seat_order())
        .any(|p| is_for_x(s, of, p, you, x) && s.seated_beside(p, left) == Some(controller))
}

/// How many filters of the targets of `def` name the permanents of a player seated beside another
/// ([`Players::NextSeated`]). Only the target of a permanent reads them, through
/// [`Filter::Whose`].
pub(super) fn seated_beside_in_targets(def: &CardDef) -> usize {
    let mut found = 0;
    let abilities = (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants));
    for ability in abilities {
        let modes = (ability.modes().into_iter()).flat_map(|modal| modal.modes.iter());
        for spec in (ability.targets().iter()).chain(modes.flat_map(|mode| mode.targets.iter())) {
            if spec.kind != vellum_card::TargetKind::Permanent {
                continue;
            }
            spec.filter.walk(&mut |node| {
                found += usize::from(matches!(
                    node,
                    Node::Filter(Filter::Whose(Players::NextSeated(of, _))) if reads(of)
                ));
            });
        }
    }
    found
}

/// The value of X by which a filter's reader names the player the Aura in `slot` enchants, for
/// [`Players::Enchanted`]: that player's seat plus one, or zero, which names nobody, for an object
/// attached to no player (see [CR 303.4b]): "The object or player an Aura is attached to is called
/// enchanted."
///
/// [CR 303.4b]: https://yawgatog.com/resources/magic-rules/#R3034b
#[inline]
pub fn enchanted_as_x<L: Layout>(s: &State<L>, slot: L::Slot) -> u32 {
    (s.object(slot).enchanted_player()).map_or(0, |player| u32::from(player.get()) + 1)
}

/// The value of X with which the permanent in `p` reads `objects`, the filter of what its ability
/// is about: the value it chose as it entered ([`State::chosen_x`]), or the player it enchants for
/// "creatures enchanted player controls" ([`enchanted_as_x`]), or the permanent itself for
/// "creatures with the same name as this creature" ([`super::object_as_x`]). One test of the table
/// for each while no card of the game can enchant a player or reads what its source is.
#[inline]
pub fn names_as_x<L: Layout>(s: &State<L>, t: &GameTable, p: L::Slot, objects: &Filter) -> u32 {
    if t.can(Capability::ReadsSourceStats) && objects.reads_names_from_source() {
        return super::object_as_x(s.object_ref(p));
    }
    if t.can(Capability::PlayerAttachments) && names_enchanted_player(objects) {
        return enchanted_as_x(s, p);
    }
    s.chosen_x(t, p, objects)
}

/// Whether `filter` asks if enchanted player controls or owns something.
#[cold]
#[inline(never)]
fn names_enchanted_player(filter: &Filter) -> bool {
    let mut names = false;
    filter.walk(&mut |node| {
        names |= matches!(
            node,
            Node::Filter(Filter::Whose(Players::Enchanted) | Filter::Owned(Players::Enchanted))
        );
    });
    names
}

/// Whether `player` is one of the players `players` names, read for `you`. Every reading of
/// a [`Players`] outside a resolution comes here: the controller or owner of an object
/// ([`Filter::Whose`]), a player a target may choose, the player of a trigger's event and a
/// player a rule is changed for.
///
/// It reads every other player as an opponent, teammates included, so it is only for a caller
/// that knows no team can matter: one of a two-player match, or one that asks about `you`
/// themselves. A caller that has the game asks [`State::is_for`].
///
/// # Panics
///
/// For players [`reads`] refuses, which nothing in a game's table says here.
#[inline]
pub fn is_for_without_teams(players: &Players, player: Seat, you: Seat) -> bool {
    match players {
        // See CR 109.5: "The words 'you' and 'your' on an object refer to the object's
        // controller".
        // See CR 102.4: "In a game that isn't a multiplayer game between teams, "your team" means
        // the same thing as "you.""
        Players::You | Players::YouAnd(Players::EachTeammate) => player == you,
        // CR 102.2: "In a two-player game, a player's opponent is the other player."
        Players::EachOpponent => player != you,
        // See CR 102.1: "A player is one of the people in the game."
        Players::EachPlayer => true,
        Players::EachTeammate => false,
        Players::Target(_)
        | Players::YouAndTarget(_)
        | Players::ControllerOf(_)
        | Players::OpponentsOfController(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::ModeChooser
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::NotedInDraft(_)
        | Players::LeastLife
        | Players::SubgameNonwinners
        | Players::ClashOpponent
        | Players::RightOfController
        | Players::NextSeated(..)
        | Players::OneOfChosen
        | Players::OtherChosen
        | Players::WhoChose(_)
        | Players::ChosenForCost
        | Players::YouAndChosen
        | Players::YouAndThatPlayer
        | Players::YouAndDefendingPlayer
        | Players::YouAndAttacked
        | Players::Unable
        | Players::OpponentsUnable
        | Players::SacrificedThisWay
        | Players::AttackedThisTurn
        | Players::ControllerWhenBlockedBy { .. }
        | Players::LostLifeThisTurn
        | Players::TargetOrController(_)
        | Players::DamagedOpponents
        | Players::VotingWithYou(_)
        | Players::YouAnd(_)
        | Players::DamagedThisWay
        | Players::Unpaid
        | Players::HighestRollers
        | Players::WithNumber(_)
        | Players::DidntDiscard(_)
        | Players::DidntDiscardCount { .. }
        | Players::DealtCombatDamageByThisThisTurn
        | Players::AttackedByThisTurn(_)
        | Players::OpponentsWhoAttackedYou
        | Players::OpponentsWho(_)
        | Players::OpponentsControllingMore(_)
        | Players::ControllingMostPermanents
        | Players::EachOther(_)
        | Players::Who(..) => {
            unreachable!("the card table refuses these players outside a resolution")
        }
    }
}

impl<L: Layout> State<L> {
    /// Whether `player` is one of the players `players` names, read for `you` in this game: as
    /// [`State::is_for`], but a teammate of `you` is none of [`Players::EachOpponent`] (see [CR 102.3]):
    /// "a player's teammates are the other players on their team, and the player's opponents are
    /// all players not on their team."
    ///
    /// # Panics
    ///
    /// For players [`reads`] refuses, which nothing in a game's table says here.
    ///
    /// [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023
    #[inline]
    pub fn is_for(&self, players: &Players, player: Seat, you: Seat) -> bool {
        is_for_team(players, player, you, self.team(player))
    }
}

/// [`State::is_for`] for a caller that can't hold the game while it asks: `team` is
/// [`State::team`] of `player`, taken beforehand (see [CR 102.3]): "the player's opponents are
/// all players not on their team."
///
/// [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023
#[inline]
pub fn is_for_team(players: &Players, player: Seat, you: Seat, team: PlayerSet) -> bool {
    if matches!(players, Players::EachOpponent) {
        !team.contains(you)
    } else if matches!(players, Players::YouAnd(Players::EachTeammate)) {
        // See CR 102.4: "A spell or ability may use the term "your team" as shorthand for "you
        // and/or your teammates.""
        team.contains(you)
    } else if matches!(players, Players::EachTeammate) {
        player != you && team.contains(you)
    } else {
        is_for_without_teams(players, player, you)
    }
}

/// How many instructions of `def` have a player choose one of the players with the lowest life total
/// or with the most life, or one of the players other than "you"
/// ([`Effect::ChooseValue`]). The instruction finds those players itself, and no other reader of a
/// filter compares life totals or leaves "you" out.
pub(super) fn chosen_among_choices(def: &CardDef) -> usize {
    let found = std::cell::Cell::new(0);
    let abilities = (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants));
    for ability in abilities {
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|instruction| {
                if let Effect::ChooseValue {
                    kind: ChosenKind::Player,
                    among:
                        Some(Filter::Whose(
                            Players::LeastLife
                            | Players::MostLife
                            | Players::EachOther(Players::You),
                        )),
                    ..
                } = instruction
                {
                    found.set(found.get() + 1);
                }
                false
            });
        }
    }
    found.get()
}

/// How many filters of `def` name "enchanted player" where a reader passes the player the Aura
/// enchants ([`enchanted_as_x`]): [`Filter::AttackingPlayer`] and [`Filter::Whose`] in the set of
/// permanents a static ability affects, which the layers read, [`Filter::Whose`] of what "enters
/// tapped" and of the creatures that attack or block if able, and [`Filter::Owned`] of the cards
/// put on the bottom of a library instead ([`Rewrite::RevealAndPutOnBottom`]). A filter of the
/// creatures attacking the player that the permanent chose is counted with them where the layers
/// read it.
pub(super) fn enchanted_in_statics(def: &CardDef) -> usize {
    let mut found = 0;
    for ability in def.faces.iter().flat_map(|face| face.abilities) {
        if let Some(LayerSpec {
            affected: Objects::All { filter, .. },
            ..
        }) = ability.layer()
        {
            filter.walk(&mut |node| {
                found += usize::from(matches!(
                    node,
                    Node::Filter(
                        Filter::AttackingPlayer(Players::Enchanted | Players::Chosen)
                            | Filter::Whose(Players::Enchanted)
                    )
                ));
            });
        }
        if let Some(Replacement {
            replaces:
                Replaced::Enters {
                    objects,
                    not_cast: false,
                },
            rewrite: Rewrite::EntersTapped,
        }) = ability.replacement()
        {
            objects.walk(&mut |node| {
                found += usize::from(matches!(
                    node,
                    Node::Filter(Filter::Whose(Players::Enchanted))
                ));
            });
        }
        if let Some(Replacement {
            replaces: Replaced::PutInto(objects, _),
            rewrite: Rewrite::RevealAndPutOnBottom,
        }) = ability.replacement()
        {
            objects.walk(&mut |node| {
                found += usize::from(matches!(
                    node,
                    Node::Filter(Filter::Owned(Players::Enchanted))
                ));
            });
        }
        // "Creatures enchanted player controls attack each combat if able." ([`names_as_x`]).
        if let Some(what @ (Governed::MustAttack(_) | Governed::BlocksAnyIfAble(_))) =
            ability.rule().map(|rule| rule.what)
            && let Some(group) = what.group()
        {
            group.filter.walk(&mut |node| {
                found += usize::from(matches!(
                    node,
                    Node::Filter(Filter::Whose(Players::Enchanted))
                ));
            });
        }
    }
    found
}

/// How many filters of `def` name "players who chose [word]" ([`Players::WhoChose`]) in the set of
/// permanents that a static ability of a face affects, which the layers read. Nothing else reads
/// them.
pub(super) fn who_chose_in_statics(def: &CardDef) -> usize {
    let mut found = 0;
    for ability in def.faces.iter().flat_map(|face| face.abilities) {
        if let Some(LayerSpec {
            affected:
                Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                },
            ..
        }) = ability.layer()
        {
            filter.walk(&mut |node| {
                found += usize::from(matches!(
                    node,
                    Node::Filter(Filter::Whose(Players::WhoChose(_)))
                ));
            });
        }
    }
    found
}

/// How many filters of `def` name one of two chosen players ([`Players::OneOfChosen`],
/// [`Players::OtherChosen`]) in damage that a replacement of a face changes: the two of
/// [`DamageMatch::BETWEEN_CHOSEN_PLAYERS`], the only match the rules read them in.
pub(super) fn pairs_in_replaced_damage(def: &CardDef) -> usize {
    let between = |ability: &&vellum_card::Ability| {
        matches!(ability.replacement(), Some(Replacement { replaces: Replaced::Damage(matching), .. })
            if **matching == DamageMatch::BETWEEN_CHOSEN_PLAYERS)
    };
    let abilities = def.faces.iter().flat_map(|face| face.abilities);
    2 * abilities.filter(between).count()
}

/// Whether `player` is an opponent of `you` whose turn it is, which is what `players` says here:
/// [`Filter::ACTIVE_OPPONENT`] is the only such filter the card table accepts
/// ([`active_opponent_targets`]). It is asked again as the spell or ability resolves (see CR
/// 608.2b).
#[cold]
#[inline(never)]
pub(super) fn is_active_opponent<L: Layout>(
    s: &State<L>,
    player: Seat,
    players: &Players,
    you: Seat,
) -> bool {
    debug_assert!(matches!(Filter::ACTIVE_OPPONENT, Filter::Whose(only) if only == players));
    player == s.turn().active() && s.are_opponents(player, you)
}

/// How many times the targets of `def` say [`Filter::ACTIVE_OPPONENT`]: as the player targeted, or
/// as the controller of a targeted permanent. Both check the active seat, also when they recheck
/// legality.
pub(super) fn active_opponent_targets(def: &CardDef) -> usize {
    let abilities = def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants));
    abilities
        .map(|ability| {
            let modes = ability
                .modes()
                .into_iter()
                .flat_map(|modal| modal.modes.iter());
            ability
                .targets()
                .iter()
                .chain(modes.flat_map(|mode| mode.targets.iter()))
                .map(|spec| match (spec.kind, spec.filter) {
                    (
                        vellum_card::TargetKind::Player | vellum_card::TargetKind::Permanent,
                        Filter::ACTIVE_OPPONENT,
                    ) => 1,
                    (vellum_card::TargetKind::Permanent, Filter::All(parts)) => (parts.iter())
                        .filter(|&&part| part == Filter::ACTIVE_OPPONENT)
                        .count(),
                    _ => 0,
                })
                .sum::<usize>()
        })
        .sum()
}

/// How many protections "from that player" the resolving effects of `def` give
/// ([`vellum_card::Protection::targeted_player`]) from a player they target, or if not `targeted`, from
/// the one whom an instruction for each player is about. Each settles the player as it begins,
/// so its filter is the only one that may name them.
pub(super) fn players_in_protections(def: &CardDef, targeted: bool) -> usize {
    let found = std::cell::Cell::new(0);
    let note = |protection: Protection| {
        let named = (protection.targeted_player())
            .is_some_and(|player| matches!(player, Players::Target(_)) == targeted);
        found.set(found.get() + usize::from(named));
    };
    for effect in (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(vellum_card::Ability::data_effects)
    {
        effect.any(&|instruction| {
            if let Effect::ChangeRule { rule, .. } = instruction
                && let Governed::PlayerProtection(from) = rule.what
            {
                note(from);
            }
            for change in instruction.modifications() {
                if let Modification::AddProtection(from) = *change {
                    note(from);
                }
            }
            false
        });
    }
    found.get()
}

/// How many player targets of `def` say "other than this permanent's owner". A player target
/// reads the source's owner itself, also when its legality is checked again; nothing else does.
pub(super) fn other_than_owner_targets(def: &CardDef) -> usize {
    let abilities = def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants));
    abilities
        .flat_map(|ability| ability.targets().iter())
        .filter(|spec| {
            spec.kind == vellum_card::TargetKind::Player
                && matches!(
                    spec.filter,
                    Filter::Whose(Players::EachOther(Players::OwnerOf(Objects::This)))
                )
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_is_among_the_players_named_for_you() {
        let (you, other) = (Seat::P0, Seat::P1);
        assert!(is_for_without_teams(&Players::You, you, you));
        assert!(!is_for_without_teams(&Players::You, other, you));
        assert!(is_for_without_teams(&Players::EachOpponent, other, you));
        assert!(!is_for_without_teams(&Players::EachOpponent, you, you));
        assert!(is_for_without_teams(&Players::EachPlayer, you, you));
        assert!(is_for_without_teams(&Players::EachPlayer, other, you));
    }
}
