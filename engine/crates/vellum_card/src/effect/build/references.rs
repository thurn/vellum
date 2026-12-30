//! Builders for the objects, players, amounts and conditions an instruction reads.

use crate::effect::{Amount, CarriedPart, Comparison, Condition, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::SpecIx;

/// "This creature", "this spell": [`Objects::This`].
pub const fn this() -> Objects {
    Objects::This
}

/// The first target: [`Objects::Target`].
pub const fn target() -> Objects {
    nth_target(0)
}

/// "It", "them", "that card": [`Objects::Those`].
pub const fn those() -> Objects {
    Objects::Those
}

/// "That card", the one an [`crate::Effect::RevealUntil`] stopped at:
/// [`Objects::LastOfThose`].
pub const fn last_of_those() -> Objects {
    Objects::LastOfThose
}

/// "The sacrificed creature", after an instruction that sacrificed it:
/// [`Objects::Sacrificed`].
pub const fn sacrificed() -> Objects {
    Objects::Sacrificed
}

/// "That card", "that spell", of a triggered ability's event: [`Objects::TriggeredOn`].
pub const fn that_card() -> Objects {
    Objects::TriggeredOn
}

/// "That Archer", "that source", of an ability that triggers as it deals damage to a permanent,
/// whose [`that_card`] is the permanent dealt the damage: [`Objects::TriggeredDealer`]. Greatbow
/// Doyen.
pub const fn that_source() -> Objects {
    Objects::TriggeredDealer
}

/// "That card from your graveyard": [`Objects::TriggeredOnIn`].
pub const fn that_card_from_your_graveyard() -> Objects {
    Objects::TriggeredOnIn(Zone::Graveyard)
}

/// "It", the card a permanent that died or was exiled became, in whichever of the two zones it
/// went to ([CR 400.7e](https://yawgatog.com/resources/magic-rules/#R4007e)): "can find the new
/// object that it became in the zone it moved to when the ability triggered". At most one of
/// the two holds it.
pub const fn that_card_where_it_went() -> Objects {
    Objects::And(
        &Objects::TriggeredOnIn(Zone::Graveyard),
        &Objects::TriggeredOnIn(Zone::Exile),
    )
}

/// "This card", in its owner's graveyard: [`Objects::ThisIn`], for an Aura's "when enchanted
/// creature dies, return this card to its owner's hand".
pub const fn this_card_in_graveyard() -> Objects {
    Objects::ThisIn(Zone::Graveyard)
}

/// The permanent that granted this ability, said by its name: [`Objects::Granter`].
pub const fn granter() -> Objects {
    Objects::Granter
}

/// "The cards exiled with this": [`Objects::ExiledWithThis`].
pub const fn exiled_with_this() -> Objects {
    Objects::ExiledWithThis
}

/// [`Objects::AssimilatedWithThis`]: "the Borg assimilated with this Saga".
pub const fn assimilated_with_this() -> Objects {
    Objects::AssimilatedWithThis
}

/// The most cards [`top_of_library`] counts: no printed card names a fixed number above 20.
pub const TOP_OF_LIBRARY_MOST: u8 = 20;

/// `Amount::Fixed(n)` at index `n`, for [`top_of_library`]'s fixed counts.
static TOP_COUNTS: [Amount; TOP_OF_LIBRARY_MOST as usize + 1] = {
    let mut amounts = [Amount::Fixed(0); TOP_OF_LIBRARY_MOST as usize + 1];
    let mut n: u8 = 0;
    while n <= TOP_OF_LIBRARY_MOST {
        amounts[n as usize] = Amount::Fixed(n);
        n += 1;
    }
    amounts
};

/// The top `count` cards of each named player's library: "the top three cards of your
/// library". For an amount that is not a fixed number, [`top_of_library_amount`].
pub const fn top_of_library(players: &'static Players, count: u8) -> Objects {
    assert!(
        count <= TOP_OF_LIBRARY_MOST,
        "top_of_library counts at most 20 cards: use top_of_library_amount"
    );
    top_of_library_amount(players, &TOP_COUNTS[count as usize])
}

/// The top `count` cards of each named player's library, `count` read as the instruction
/// applies: "the top X cards of your library, where X is one plus the mana value of the
/// sacrificed artifact" (Memorial Vault), "the top X plus one cards of your library"
/// (Epiphany at the Drownyard).
pub const fn top_of_library_amount(players: &'static Players, count: &'static Amount) -> Objects {
    Objects::LibraryTop { players, count }
}

/// The bottom `count` cards of each named player's library, `count` read as the instruction
/// applies: "that many cards from the bottom of your library" (The Temporal Anchor).
pub const fn bottom_of_library(players: &'static Players, count: &'static Amount) -> Objects {
    Objects::LibraryBottom { players, count }
}

/// Each named player's library without its bottom `count` cards: "all but the bottom card of each
/// opponent's library" (Jace, Reality Sculptor).
pub const fn all_but_bottom_of_library(players: &'static Players, count: u8) -> Objects {
    Objects::AllButLibraryBottom { players, count }
}

/// The set minus the objects the preceding instruction acted on.
pub const fn except_those(objects: &'static Objects) -> Objects {
    Objects::ExceptThose(objects)
}

/// The set minus what the preceding instruction took from the battlefield under `players`'
/// control ([`Objects::ExceptThoseOf`]).
pub const fn except_those_of(objects: &'static Objects, players: &'static Players) -> Objects {
    Objects::ExceptThoseOf(objects, players)
}

/// The members of `objects` that pass `filter`: "a creature card from among them" of the
/// cards just revealed is `matching(&top_of_library(&you(), 10), creature())`.
pub const fn matching(objects: &'static Objects, filter: Filter) -> Objects {
    Objects::Matching(objects, filter)
}

/// The `n`th target, counting from 0.
pub const fn nth_target(n: u8) -> Objects {
    Objects::Target(SpecIx::new(n))
}

/// "All [filter] that were attached to it": [`Objects::WasAttachedToTarget`] of the `n`th
/// target.
pub const fn was_attached_to_target(n: u8, filter: &'static Filter) -> Objects {
    Objects::WasAttachedToTarget(SpecIx::new(n), filter)
}

/// "That creature" that the `n`th target was attached to: [`Objects::HostOfTarget`].
pub const fn host_of_target(n: u8) -> Objects {
    Objects::HostOfTarget(SpecIx::new(n))
}

/// The cards in `zone` that `players` own and that pass `filter`: [`Objects::InZoneOf`].
/// On the battlefield, this selects by controller.
pub const fn cards_in(zone: Zone, players: &'static Players, filter: Filter) -> Objects {
    Objects::InZoneOf {
        zone,
        players,
        filter,
    }
}

/// "[Filter] permanents", every player's: the objects on the battlefield that pass `filter`.
/// "Destroy all creatures" is `destroy(permanents(creature()))`.
pub const fn permanents(filter: Filter) -> Objects {
    Objects::All {
        zone: Zone::Battlefield,
        filter,
    }
}

/// Permanents these players control that pass `filter`.
pub const fn permanents_controlled_by(players: &'static Players, filter: Filter) -> Objects {
    cards_in(Zone::Battlefield, players, filter)
}

/// "[Players]'s hand": every card in it.
pub const fn hand_of(players: &'static Players) -> Objects {
    cards_in(Zone::Hand, players, Filter::Any)
}

/// "[Players]'s library": every card in it.
pub const fn library_of(players: &'static Players) -> Objects {
    cards_in(Zone::Library, players, Filter::Any)
}

/// "[Players]'s graveyard": every card in it.
pub const fn graveyard_of(players: &'static Players) -> Objects {
    cards_in(Zone::Graveyard, players, Filter::Any)
}

/// "You": [`Players::You`].
pub const fn you() -> Players {
    Players::You
}

/// "Each opponent": [`Players::EachOpponent`].
pub const fn each_opponent() -> Players {
    Players::EachOpponent
}

/// "Each player": [`Players::EachPlayer`].
pub const fn each_player() -> Players {
    Players::EachPlayer
}

/// "Target player" or "target opponent", where it is the first target: [`Players::Target`].
pub const fn target_player() -> Players {
    nth_target_player(0)
}

/// "You and target player" or "you and target opponent", where it is the first target:
/// [`Players::YouAndTarget`].
pub const fn you_and_target_player() -> Players {
    Players::YouAndTarget(SpecIx::new(0))
}

/// The first target's controller, "its controller": [`Players::ControllerOf`].
pub const fn its_controller() -> Players {
    Players::ControllerOf(target())
}

/// The first target's owner, "its owner": [`Players::OwnerOf`].
pub const fn its_owner() -> Players {
    Players::OwnerOf(target())
}

/// "That player" in a [`for_each_player`](super::for_each_player) or an event that names a
/// player: [`Players::ThatPlayer`].
pub const fn that_player() -> Players {
    Players::ThatPlayer
}

/// "Defending player" in a triggered ability on a creature's attack:
/// [`Players::DefendingPlayer`].
pub const fn defending_player() -> Players {
    Players::DefendingPlayer
}

/// The player chosen for the `n`th target, counting from 0.
pub const fn nth_target_player(n: u8) -> Players {
    Players::Target(SpecIx::new(n))
}

/// The targeted player or planeswalker and the creatures controlled by that player or that
/// planeswalker's controller ([`Recipients::TargetAndCreatures`]).
pub const fn target_and_their_creatures(index: SpecIx) -> Recipients {
    Recipients::TargetAndCreatures(index)
}

impl Recipients {
    /// "That player or planeswalker", said by a delayed triggered ability of the target that the
    /// [`crate::Effect::Delay`] making it carries ([`super::delay_with`] of
    /// [`Objects::Target`]), which may be a player or a permanent. Only one of the two is there: an
    /// ability that carries a permanent is about no player, and one that carries a player carries
    /// no object. An [`crate::Effect::DealDamage`] of an amount that is not divided and a prevention of
    /// damage to it read it. Quenchable Fire, Guardian Angel.
    pub const CARRIED_TARGET: Recipients = Recipients::Both(Players::ThatPlayer, Objects::Carried);
    /// "That permanent or player", said by an ability of [`crate::Trigger::deals_exactly_to_each`] of
    /// what was dealt the damage. Only one of the two is there, as for
    /// [`Recipients::CARRIED_TARGET`], so a permanent that has left the battlefield is dealt nothing
    /// and neither is its controller. Only an [`crate::Effect::DealDamage`] of an amount that is not
    /// divided reads it.
    pub const DAMAGED: Recipients = Recipients::Both(Players::ThatPlayer, Objects::TriggeredOn);
}

/// "That player or planeswalker" in a delayed triggered ability that carries a target which may be
/// either ([`Recipients::CARRIED_TARGET`]).
pub const fn carried_target() -> Recipients {
    Recipients::CARRIED_TARGET
}

/// "Its controller", of any objects.
pub const fn controller_of(objects: Objects) -> Players {
    Players::ControllerOf(objects)
}

/// Opponents of the last controller of these objects: [`Players::OpponentsOfController`].
pub const fn opponents_of_controller(objects: Objects) -> Players {
    Players::OpponentsOfController(objects)
}

/// "Its owner", of any objects.
pub const fn owner_of(objects: Objects) -> Players {
    Players::OwnerOf(objects)
}

/// "Each player other than [players]": [`Players::EachOther`].
pub const fn each_player_other_than(players: &'static Players) -> Players {
    Players::EachOther(players)
}

/// X: [`Amount::X`].
pub const fn x() -> Amount {
    Amount::X
}

/// "That many": [`Amount::ThatMany`].
pub const fn that_many() -> Amount {
    Amount::ThatMany
}

/// "That card", the object a delayed triggered ability carries: [`Objects::Carried`].
pub const fn carried_object() -> Objects {
    Objects::Carried
}

/// The carried objects the delayed triggered ability's controller still controls.
pub const fn carried_objects_you_control() -> Objects {
    Objects::CarriedYouControl
}

/// "That card", of a delayed triggered ability that carries it and others: [`CarriedPart::First`].
pub const fn first_carried() -> Objects {
    Objects::CarriedPart(CarriedPart::First)
}

/// "The other cards exiled this way", of a delayed triggered ability: [`CarriedPart::Others`].
pub const fn other_carried() -> Objects {
    Objects::CarriedPart(CarriedPart::Others)
}

/// The number a delayed triggered ability carries: [`Amount::Carried`].
pub const fn carried() -> Amount {
    Amount::Carried
}

/// "If you do": [`Condition::Did`].
pub const fn if_you_do() -> Condition {
    Condition::Did
}

/// "If you win the flip": [`Condition::WonFlip`].
pub const fn if_you_win_the_flip() -> Condition {
    Condition::WonFlip
}

/// "If you win", after a clash: [`Condition::WonClash`].
pub const fn if_you_win_the_clash() -> Condition {
    Condition::WonClash
}

/// "If you lose the flip": not [`Condition::WonFlip`]. After an instruction for a flip won, which
/// has an outcome of its own, the flip can't be asked about any more: write both ways as one
/// [`crate::effect::build::if_else`].
pub const fn if_you_lose_the_flip() -> Condition {
    Condition::Not(&Condition::WonFlip)
}

/// "If there is a [object]", as "if you control an artifact": at least one of `objects`.
pub const fn exists(objects: &'static Objects) -> Condition {
    Condition::Compare(
        Amount::Count(objects),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}
