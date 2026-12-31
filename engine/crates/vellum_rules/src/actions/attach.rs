//! Attach ([CR 701.3](https://yawgatog.com/resources/magic-rules/#R7013)).
//!
//! Implements: CR 301.5c, CR 301.6, CR 303.4d, CR 701.3, CR 702.5a, CR 702.5c, CR 702.6e, CR 702.16c, CR 702.16d, CR 702.103b, CR 702.151b

use vellum_card::{
    AbilityKind, ObjectAbility, Objects, Players, Prompt, Purpose, TargetKind, TargetSpec,
};
use vellum_kernel::event::Event;
use vellum_kernel::memos::LinkKind;
use vellum_kernel::reference::{Permanent, Permanents};
use vellum_kernel::state::LastKnown;

use crate::bitboard::Bitboard;
use crate::card::{Stop, Subtype, Types};
use crate::continuous::rule_change;
use crate::departed::departed_matches;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::protection;
use crate::state::{Continuous, Duration, LayerChange, State};
use crate::table::{Capability, GameTable};

mod as_attached;
pub(crate) mod each_to_opponent;

/// Whether the Aura in `aura`, on the battlefield, may enchant the object in `host`, on the
/// battlefield or in a graveyard.
///
/// [CR 702.5c](https://yawgatog.com/resources/magic-rules/#R7025c): "If an Aura has
/// multiple instances of enchant, all of them apply. ... The Aura can enchant only objects or
/// players that match all of its enchant abilities." An
/// Aura's enchant abilities are what the spell abilities it has now target
/// ([`State::abilities`](crate::state::State::abilities)): its own, less one an effect
/// removed, and one an effect granted, as Animate Dead loses "enchant creature card in a
/// graveyard" and gains "enchant creature put onto the battlefield with this Aura". An Aura
/// with none left is restricted by none.
///
/// [CR 303.4d](https://yawgatog.com/resources/magic-rules/#R3034d): "An Aura can't enchant
/// itself. ... An Aura that's also a creature can't enchant anything."
///
/// A permanent that says it "can't be enchanted" takes no Aura and keeps none
/// ([`rule_change::may_join_auras`]). One of the permanents that another says "can't be enchanted"
/// takes none either ([`rule_change::cant_be_enchanted`]), but an Aura that is attached to it stays
/// ([`may_stay_enchanting`]).
pub fn may_enchant<L: Layout>(s: &State<L>, t: &GameTable, aura: L::Slot, host: L::Slot) -> bool {
    enchants(s, t, aura, host, || {
        protection::protected(s, t, host, aura) || rule_change::cant_be_enchanted(s, t, host)
    })
}

/// Whether the Aura in `aura`, on the battlefield, could have enchanted the permanent that was in
/// `host` and has left, as `row` says it last existed there (see CR 608.2h). Of its protections, the
/// row keeps only those from colors and from card types, so a rarer quality, such as "from multicolored",
/// is not asked about.
#[cold]
#[inline(never)]
pub(crate) fn could_have_enchanted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    aura: L::Slot,
    (host, row): (L::Slot, &LastKnown<L>),
) -> bool {
    let protection = row.derived.protection;
    let threat = s.derived(aura);
    if protection.colors().intersects(threat.colors)
        || protection.types().intersects(threat.types)
        || protection.from_colorless() && threat.colors.is_empty()
    {
        return false;
    }
    may_enchant_host(s, t, aura, |ability, spec| {
        let words = s.ability_words(t, aura, ability);
        !spec.with_this
            && spec.kind.allows_permanent()
            && departed_matches(s, t, spec.filter, (host, row), s.controller(aura), &words)
    })
}

/// Whether the Aura in `aura` may stay attached to the object in `host`: it may enchant it
/// ([`may_enchant`]), but that an effect which gives the host protection may say that it doesn't
/// remove the Aura (see CR 702.16n).
pub(crate) fn may_stay_enchanting<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    aura: L::Slot,
    host: L::Slot,
) -> bool {
    enchants(s, t, aura, host, || protection::removes(s, t, host, aura))
}

fn enchants<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    aura: L::Slot,
    host: L::Slot,
    protected: impl Fn() -> bool,
) -> bool {
    if aura == host || is_creature(s, aura) {
        return false;
    }
    may_enchant_host(s, t, aura, |ability, spec| {
        enchantable(s, t, spec, aura, host, ability) && !protected()
    }) && rule_change::may_join_auras(s, t, aura, host)
}

/// Whether the Aura in `aura` is also a creature, which can't enchant anything (CR 303.4d).
fn is_creature<L: Layout>(s: &State<L>, aura: L::Slot) -> bool {
    s.derived(aura).types.contains(Types::CREATURE)
}

/// Whether an Aura can enchant a player. Enchant abilities govern the attachment
/// ([CR 702.5a]): "The enchant ability restricts what an Aura spell can target
/// and what an Aura can enchant." Protection also restricts the attachment, even
/// if the Aura entered without targeting (see [CR 702.16j]): "Such a permanent or
/// player can't be targeted by spells or abilities and can't be enchanted by Auras." Protection
/// from a player stops the Auras that player controls (see CR 702.16k), and protection from a
/// quality those that have it (see CR 702.16c).
///
/// [CR 702.5a]: https://yawgatog.com/resources/magic-rules/#R7025a
/// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
pub(crate) fn may_enchant_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    aura: L::Slot,
    player: Seat,
) -> bool {
    s.players().contains(player)
        && !is_creature(s, aura)
        && !crate::continuous::rule_change::protected_from(
            s,
            t,
            player,
            crate::replacement::protection::Threat::Aura(aura),
            || Some(s.controller(aura)),
        )
        && may_enchant_host(s, t, aura, |_, spec| {
            !spec.with_this
                && crate::casting::player_matches(
                    s,
                    t,
                    Some(s.object_ref(aura)),
                    spec,
                    player,
                    s.controller(aura),
                    None,
                )
        })
}

fn may_enchant_host<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    aura: L::Slot,
    allows: impl Fn(ObjectAbility, &TargetSpec) -> bool,
) -> bool {
    if s.derived(aura).types.contains(Types::CREATURE) {
        return false;
    }
    s.abilities(t, aura)
        .filter(|(_, ability)| ability.kind() == AbilityKind::Spell)
        .all(|(ability, printed)| {
            crate::coverage::hit(printed);
            printed.targets().iter().all(|spec| allows(ability, spec))
        })
        && (!t.can(Capability::AttachmentStateChecks) || bestowed_allows(s, t, aura, &allows))
}

/// Whether the enchant creature a bestowed Aura gains allows the attachment `allows` asks
/// about ([CR 702.103b]): "As a spell cast bestowed is put onto the stack, it becomes an Aura
/// enchantment and gains enchant creature. It is a bestowed Aura spell, and the permanent it
/// becomes as it resolves will be a bestowed Aura." Its face lists none of its own. Another
/// Aura has no such ability, so it allows any.
///
/// [CR 702.103b]: https://yawgatog.com/resources/magic-rules/#R702103b
#[cold]
#[inline(never)]
fn bestowed_allows<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    aura: L::Slot,
    allows: impl Fn(ObjectAbility, &TargetSpec) -> bool,
) -> bool {
    !s.bestowed(t, aura)
        || vellum_card::BESTOW_ENCHANT
            .targets()
            .iter()
            .all(|spec| allows(ObjectAbility::own(0), spec))
}

/// Whether one enchant ability, the target spec of an Aura's spell ability, allows the Aura in
/// `aura` to enchant the object in `host`: an object in the zone the spec chooses from, which
/// passes its filter read for the Aura's controller. The caller asks whether the host has
/// protection from the Aura ([CR 702.16c]): "A permanent or player with protection can’t be
/// enchanted by Auras that have the stated quality."
///
/// [CR 702.16c]: https://yawgatog.com/resources/magic-rules/#R70216c
fn enchantable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    aura: L::Slot,
    host: L::Slot,
    ability: ObjectAbility,
) -> bool {
    let zone = s.object(host).zone();
    let in_zone = match spec.kind {
        TargetKind::Permanent
        | TargetKind::PermanentOrPlayer
        | TargetKind::PermanentOrOpponent
        | TargetKind::DamagedPermanentOrPlayer
        | TargetKind::SpellOrPermanent => zone == crate::state::Zone::Battlefield,
        TargetKind::GraveyardCard => zone == crate::state::Zone::Graveyard,
        TargetKind::GraveyardOrExiledCard => {
            matches!(
                zone,
                crate::state::Zone::Graveyard | crate::state::Zone::Exile
            )
        }
        TargetKind::PermanentOrGraveyardCard => {
            matches!(
                zone,
                crate::state::Zone::Battlefield | crate::state::Zone::Graveyard
            )
        }
        TargetKind::PermanentOrExiledCard => {
            matches!(
                zone,
                crate::state::Zone::Battlefield | crate::state::Zone::Exile
            )
        }
        // This host is an object. The engine has no attachment to a spell or ability.
        TargetKind::ExiledCard => zone == crate::state::Zone::Exile,
        // Nor has it one to a card in the ante zone.
        TargetKind::Player
        | TargetKind::AnteCard
        | TargetKind::Spell
        | TargetKind::SpellPermanentOrGraveyardCard
        | TargetKind::Ability
        | TargetKind::ActivatedAbility
        | TargetKind::LoyaltyAbility
        | TargetKind::TriggeredAbility
        | TargetKind::SpellOrTriggeredAbility
        | TargetKind::SpellOrAbility => false,
    };
    // "Enchant creature with another Aura attached to it" reads this Aura as X, to leave it out
    // ([`vellum_card::Filter::EnchantedByAnother`]).
    let x = if t.can(Capability::ManaValueAmount) && spec.filter.reads_other_auras() {
        crate::filter::object_as_x(s.object_ref(aura))
    } else {
        0
    };
    in_zone
        && (!spec.with_this
            || s.linked(LinkKind::PutOntoBattlefieldWith, s.object_ref(aura))
                .contains(host))
        && spec.filter.matches_x(
            s,
            t,
            host,
            s.controller(aura),
            &s.ability_words(t, aura, ability),
            x,
        )
}

/// Whether the Equipment in `equipment` may be attached to the permanent in `host`, both on
/// the battlefield.
///
/// [CR 301.5c](https://yawgatog.com/resources/magic-rules/#R3015c): "An Equipment that's also
/// a creature can't equip a creature unless that Equipment has reconfigure ... An Equipment
/// that loses the subtype 'Equipment' can't equip a creature. An Equipment can't equip
/// itself." Whether it has reconfigure is read from its copiable values, so an Equipment
/// creature with reconfigure may be attached by any effect, as Lion Sash's ruling says of
/// Brass Squire's, unless an effect has removed its abilities.
///
/// [CR 701.3b](https://yawgatog.com/resources/magic-rules/#R7013b): "If an effect tries to
/// attach an object that isn't an Aura, Equipment, or Fortification to another object or
/// player, the effect does nothing and the first object doesn't move." An Aura is asked
/// whether its enchant abilities allow the host instead.
///
/// [CR 702.16d](https://yawgatog.com/resources/magic-rules/#R70216d): "A permanent with
/// protection can’t be equipped by Equipment that have the stated quality".
///
/// An Equipment that "can be attached only to" some creatures may be attached to no other
/// ([`rule_change::may_be_attached_to`]).
///
/// A Fortification is asked the same of a land ([CR 301.6]): "A Fortification can be attached to a
/// land. It can’t legally be attached to an object that isn’t a land. ... Rules 301.5a–f apply to
/// Fortifications in relation to lands just as they apply to Equipment in relation to creatures,
/// with one clarification relating to rule 301.5c: a Fortification that’s also a creature (not a
/// land) can’t fortify a land."
///
/// [CR 301.6]: https://yawgatog.com/resources/magic-rules/#R3016
pub(crate) fn may_equip_in<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    equipment: L::Slot,
    host: L::Slot,
) -> bool {
    may_equip_one_of(s, t, equipment, host, Types::CREATURE, || {
        protection::protected(s, t, host, equipment)
    })
}

/// [`may_equip_in`] with a host of one of `types` rather than a creature, for an instruction that
/// attaches the Equipment to it "as though" it were one ([`equip_planeswalker`]).
fn may_equip_one_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    equipment: L::Slot,
    host: L::Slot,
    types: Types,
    protected: impl Fn() -> bool,
) -> bool {
    let (gear, permanent) = (s.derived(equipment), s.derived(host));
    let is = |subtype| t.subtypes().has(subtype).of(gear.subtypes);
    let hosts = permanent.types.intersects(types) && is(Subtype::Equipment)
        || permanent.types.contains(Types::LAND) && is(Subtype::Fortification);
    hosts
        && equipment != host
        && (!gear.types.contains(Types::CREATURE)
            || reconfigures(s, t, equipment) && !s.lost_beyond_mana(equipment))
        && !protected()
        && rule_change::may_be_attached_to(s, t, equipment, host)
}

/// Whether the Equipment in `equipment` may stay attached to the permanent in `host`: it may
/// be attached there ([`may_equip_in`]), and it is not a creature. An Equipment with reconfigure
/// stops being a creature as it is attached (CR 702.151b), so one that is a creature while
/// attached became one after that, and becomes unattached, as Lion Sash's ruling says of
/// March of the Machines.
pub(crate) fn may_stay_equipped<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    equipment: L::Slot,
    host: L::Slot,
) -> bool {
    // Attached already, so an effect that "doesn't remove" it leaves it there (see CR 702.16n).
    !s.derived(equipment).types.contains(Types::CREATURE)
        && may_equip_one_of(s, t, equipment, host, Types::CREATURE, || {
            protection::removes(s, t, host, equipment)
        })
}

/// Whether the permanent in `slot` has reconfigure in its copiable values.
#[cold]
#[inline(never)]
fn reconfigures<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.definition(slot).facts(t).reconfigures()
}

/// Ends the effects that last until `permanent` becomes unattached (CR 702.151b, and see
/// [CR 701.3d](https://yawgatog.com/resources/magic-rules/#R7013d)): "If an Aura, Equipment, or
/// Fortification that was attached to an object or player ceases to be attached to it, that
/// counts as". Every path that unattaches a permanent, or attaches one
/// that is attached to something else, calls it.
pub(crate) fn end_while_attached<L: Layout>(s: &mut State<L>, permanent: Permanent<L>) {
    s.end_while_attached(permanent);
}

/// Match all detachments of a single instruction or state-based check before any attachment
/// changes (see CR 603.10c).
pub(crate) fn before_unattaching<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    mut selected: Permanents<L>,
) -> Result<(), Full> {
    if !selected.is_empty()
        && t.listens_anywhere()
            .hears(vellum_kernel::event::EventKind::BecomesUnattached)
    {
        while let Some(permanent) = s.next_permanent(&mut selected) {
            crate::stack::trigger::unattaching(s, t, permanent.slot())?;
        }
    }
    Ok(())
}

/// Unattaches `permanent` from what it is attached to, leaving it on the battlefield, and ends
/// what lasted while it was attached ([`end_while_attached`]).
pub(crate) fn unattach<L: Layout>(s: &mut State<L>, permanent: Permanent<L>) {
    s.unattach(permanent);
    end_while_attached(s, permanent);
}

/// Reconfigure's rule, of an Equipment that was just attached or entered attached
/// ([CR 702.151b]): "Attaching an Equipment with reconfigure to another creature causes the
/// Equipment to stop being a creature until it becomes unattached from
/// that creature." An effect, not a reading of its abilities, so it goes on if the Equipment
/// loses them, and its timestamp is the attachment's: an earlier effect that makes it a
/// creature loses to it, and a later one wins (Lion Sash's rulings). Its type change also
/// drops the creature types it had (see [CR 205.1a]): "If an object's card type is removed,
/// the subtypes correlated with that card type will remain if they are also the subtypes of a
/// card type the object currently has; otherwise, they are also removed".
///
/// [CR 702.151b]: https://yawgatog.com/resources/magic-rules/#R702151b
/// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
#[cold]
#[inline(never)]
pub(crate) fn stop_being_a_creature<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    equipment: Permanent<L>,
) -> Result<(), Full> {
    if !reconfigures(s, t, equipment.slot()) {
        return Ok(());
    }
    let change = Continuous::Layer(equipment, LayerChange::RemoveTypes(Types::CREATURE));
    let source = s.card_really_is(equipment.slot());
    s.start_effect(source, change, Duration::WhileAttached)
}

/// [`Effect::Attach`](vellum_card::Effect::Attach): "Attach [an Equipment] to [a creature]",
/// or "attach this Aura to it". The outcome is what moved, if it did.
///
/// [CR 701.3b](https://yawgatog.com/resources/magic-rules/#R7013b): "If an effect tries to
/// attach an Aura, Equipment, or Fortification to an object or player it can't be attached
/// to, the Aura, Equipment, or Fortification doesn't move. If an effect tries to attach an
/// Aura, Equipment, or Fortification to the object or player it's already attached to, the
/// effect does nothing." An Equipment or a creature that has left the battlefield is not
/// there to attach (see CR 400.7), and an Equipment can't equip more than one creature
/// (see CR 301.5c). Several Equipment go onto the creature one after another ([`several`]). An Aura moves
/// onto what its enchant abilities allow ([`may_enchant`]).
///
/// An Equipment that made several creatures can equip only one of them (see CR 301.5c).
/// Its ability's controller chooses among the legal hosts as it resolves.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    to: Objects,
) -> Result<Outcome<L>, Stop> {
    let attachments = run.permanents(objects).slots();
    let hosts = run.permanents(to).slots();
    let Some(host) = hosts.min(|slot| slot) else {
        // "Attach ... to target permanent or player": a player target takes the Auras, and no
        // Equipment can be attached to one (see CR 301.5).
        if let Objects::Target(spec) = to
            && run
                .scene()
                .players(Players::Target(spec))
                .in_seat_order()
                .next()
                .is_some()
        {
            return Ok(to_player(run, objects, Players::Target(spec))?);
        }
        let Some(attached) = run.state().each_token(attachments).sole() else {
            return Ok(Outcome::NOTHING);
        };
        let Some(host) = run.scene().objects(to).min(|slot| slot) else {
            return Ok(Outcome::NOTHING);
        };
        return Ok(attach_to_card(run, attached, host)?);
    };
    let Some(attached) = run.state().each_token(attachments).sole() else {
        return Ok(several(run, attachments, host)?);
    };
    if objects == Objects::This
        && to == Objects::Those
        && (run.state().each_token(hosts).several() || run.state().multiplicity(host) > 1)
        && run
            .game()
            .table
            .subtypes()
            .has(Subtype::Equipment)
            .of(run.state().derived(attached).subtypes)
    {
        return attach_to_one_of(run, attached, hosts);
    }
    Ok(attach_one(run, attached, host, Types::CREATURE)?)
}

/// A replacement can create several creatures instead of one. The controller chooses one
/// without targeting it (see [CR 608.2d]): "The player can’t choose an option that’s illegal
/// or impossible". Even identical tokens must be individually selectable because the chosen
/// one will carry the Equipment.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
fn attach_to_one_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    equipment: L::Slot,
    hosts: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let player = run.you();
    let (game, resolution) = run.resolving();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let mut legal = hosts.filter(|host| may_equip_in(game.state, game.table, equipment, host));
    if legal.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    if game.state.has_stacks() {
        for slot in legal.one_per_stack().sorted(|slot| slot) {
            while game.state.multiplicity(slot) > 1 {
                legal.insert(crate::zones::tokens::stack::split_one(
                    game.state, game.sink, slot,
                )?);
            }
        }
    }
    let host = if let Some(only) = game.state.each_token(legal).sole() {
        only
    } else {
        let count = u16::try_from(game.state.each_token(legal).count())
            .expect("a count of permanent slots");
        let prompt = Prompt::new(Purpose::Attach).count(count).most(1);
        choices::pick_prepared(
            game,
            resolution,
            player,
            legal,
            prompt,
            Bitboard::single(equipment),
        )?
    };
    Ok(attach_one(run, equipment, host, Types::CREATURE)?)
}

/// Attaches the Aura in `attached` to a non-battlefield card in `host` (such as an instant card in
/// a graveyard for Spellweaver Volute), if it may enchant it and isn't already attached there.
/// Uses `unattach` + `arrive` so `vellum_kernel` needs no new mutator here; `unattach` marks
/// `derived_dirty` as `arrive` asserts, and the Aura's tapped state, face, controller, and counters
/// are preserved. Note: `arrive` does not assign a new timestamp (see CR 613.7e); that requires a
/// `State::attach_to_card` helper in `vellum_kernel` in a follow-up.
#[cold]
#[inline(never)]
fn attach_to_card<L: Layout>(
    run: &mut Run<'_, '_, L>,
    attached: L::Slot,
    host: L::Slot,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    let (s, t) = (&*game.state, game.table);
    let aura = t
        .subtypes()
        .has(Subtype::Aura)
        .of(s.derived(attached).subtypes);
    if !aura || s.object(attached).attached_to() == Some(host) || !may_enchant(s, t, attached, host)
    {
        return Ok(Outcome::NOTHING);
    }
    let attached = crate::zones::tokens::stack::split_one(game.state, game.sink, attached)?;
    let attachment = game
        .state
        .permanent_at(attached)
        .expect("a selected attachment");
    if game.state.object(attached).attached_to().is_some() {
        crate::stack::trigger::unattaching(game.state, game.table, attached)?;
        end_while_attached(game.state, attachment);
    }
    let tapped = game.state.object(attached).is_tapped();
    let face = game.state.object(attached).face();
    game.state.unattach(attachment);
    game.state.arrive(
        attachment,
        vellum_kernel::mutate::Arrival {
            tapped,
            attacking: None,
            controller: None,
            face,
            counters: None,
            attach: Some(vellum_kernel::Attachment::Object(host)),
        },
    )?;
    game.sink.note(Event::Attached {
        slot: attached,
        host,
    });
    if (game.table.listens_anywhere()).hears(vellum_kernel::event::EventKind::BecomesAttached) {
        crate::stack::trigger::attached(game, attached, host)?;
    }
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(
        game.state,
        crate::bitboard::Bitboard::single(attached),
    ))
}

/// [`Effect::EquipPlaneswalker`](vellum_card::Effect::EquipPlaneswalker): equip planeswalker's
/// effect ([CR 702.6e]): "Attach this permanent to target planeswalker you control as though that
/// planeswalker were a creature." State-based actions then unattach it from a permanent that is
/// not a creature (see CR 704.5n), unless an ability of the Equipment has made the planeswalker
/// one. The outcome is the Equipment, if it moved.
///
/// [CR 702.6e]: https://yawgatog.com/resources/magic-rules/#R7026e
#[cold]
#[inline(never)]
pub(crate) fn equip_planeswalker<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let equipment = crate::zones::tokens::stack::sole_permanent(run, Objects::This);
    let host = run.permanents(to).slots().min(|slot| slot);
    let (Some(equipment), Some(host)) = (equipment, host) else {
        return Ok(Outcome::NOTHING);
    };
    attach_one(run, equipment, host, Types::PLANESWALKER)
}

/// Attaches `attachments`, several Equipment or none, to the permanent in `host`, one after another
/// in the order the player chose them ([`Run::in_picked_order`]), so the last gets the latest
/// timestamp (see [CR 613.7e]): "An Aura, Equipment, or Fortification receives a new timestamp each
/// time it becomes attached to an object or player." The outcome is those that moved.
///
/// [CR 613.7e]: https://yawgatog.com/resources/magic-rules/#R6137e
#[cold]
#[inline(never)]
fn several<L: Layout>(
    run: &mut Run<'_, '_, L>,
    attachments: Bitboard<L::Slot>,
    host: L::Slot,
) -> Result<Outcome<L>, Full> {
    let mut moved = Bitboard::EMPTY;
    for attached in run.in_picked_order(attachments)? {
        // Whether the next one may be attached is read from the layers the last one changed.
        let game = run.game();
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        moved |= attach_one(run, attached, host, Types::CREATURE)?.objects;
    }
    Ok(Outcome::acted_on(run.state(), moved))
}

fn is_aura<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    (t.subtypes().has(Subtype::Aura)).of(s.derived(slot).subtypes)
}

/// Whether the Aura or Equipment in `attachment` may be attached to the permanent in `host`.
pub(crate) fn may_attach<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attachment: L::Slot,
    host: L::Slot,
) -> bool {
    if is_aura(s, t, attachment) {
        may_enchant(s, t, attachment, host)
    } else {
        may_equip_in(s, t, attachment, host)
    }
}

/// Attaches the permanent in `attached` to the one in `host`, if it may be and isn't already. An
/// Equipment goes only onto a permanent of one of `types`.
fn attach_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    attached: L::Slot,
    host: L::Slot,
    types: Types,
) -> Result<Outcome<L>, Full> {
    onto(run.game(), attached, host, types)
}

/// [`attach_one`] outside the instructions of a spell or ability: also how an Aura is attached as it
/// is turned face up ([`vellum_card::Rewrite::MayAttachTo`]).
pub(crate) fn onto<L: Layout>(
    game: &mut Game<'_, L>,
    attached: L::Slot,
    host: L::Slot,
    types: Types,
) -> Result<Outcome<L>, Full> {
    let (s, t) = (&*game.state, game.table);
    let aura = is_aura(s, t, attached);
    let may = if aura {
        may_enchant(s, t, attached, host)
    } else {
        may_equip_one_of(s, t, attached, host, types, || {
            protection::protected(s, t, host, attached)
        })
    };
    if s.object(attached).attached_to() == Some(host) || !may {
        return Ok(Outcome::NOTHING);
    }
    let attached = crate::zones::tokens::stack::split_one(game.state, game.sink, attached)?;
    let host = crate::zones::tokens::stack::split_one(game.state, game.sink, host)?;
    let attachment = game
        .state
        .permanent_at(attached)
        .expect("a selected attachment");
    let target = game.state.permanent_at(host).expect("a selected host");
    let chosen = if game.table.can(Capability::ActsAsAttached) {
        as_attached::chosen(game, attached, host)?
    } else {
        as_attached::Chosen::default()
    };
    // Moving from another host is becoming unattached from it (see CR 701.3d).
    if game.state.object(attached).attached_to().is_some() {
        crate::stack::trigger::unattaching(game.state, game.table, attached)?;
        end_while_attached(game.state, attachment);
    }
    game.state.attach(attachment, target);
    // Before the layers are read again, so that what it is attached to is never a copy of the
    // card chosen before.
    if let Some(card) = chosen.card {
        game.state.keep_entry_choice(attachment, card)?;
    }
    for value in chosen.values {
        game.state.keep_last_chosen(attached, value)?;
    }
    if !aura {
        stop_being_a_creature(game.state, game.table, attachment)?;
    }
    game.sink.note(Event::Attached {
        slot: attached,
        host,
    });
    if (game.table.listens_anywhere()).hears(vellum_kernel::event::EventKind::BecomesAttached) {
        crate::stack::trigger::attached(game, attached, host)?;
    }
    // An instruction after this one may read the layer results of either permanent.
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    crate::continuous::bound::settle_unmatched(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(
        game.state,
        crate::bitboard::Bitboard::single(attached),
    ))
}

/// The Auras among `aura` that [`Effect::AttachToPlayer`](vellum_card::Effect::AttachToPlayer)
/// would move, and the player it would move them to. One that has left the battlefield (see CR
/// 400.7), is on that player already or can't enchant them doesn't move ([CR 701.3b]): "If an
/// effect tries to attach an Aura, Equipment, or Fortification to an object or player it can't
/// be attached to, the Aura, Equipment, or Fortification doesn't move."
///
/// [CR 701.3b]: https://yawgatog.com/resources/magic-rules/#R7013b
pub(crate) fn player_moves<L: Layout>(
    run: &mut Run<'_, '_, L>,
    aura: Objects,
    player: Players,
) -> Option<(Bitboard<L::Slot>, Seat)> {
    let attachments = run.permanents(aura).slots();
    let player = run.scene().players(player).in_seat_order().next()?;
    let game = run.game();
    let (s, t) = (&*game.state, game.table);
    let moving = attachments.filter(|slot| {
        is_aura(s, t, slot)
            && s.object(slot).enchanted_player() != Some(player)
            && may_enchant_player(s, t, slot, player)
    });
    (!moving.is_empty()).then_some((moving, player))
}

/// [`Effect::AttachToPlayer`](vellum_card::Effect::AttachToPlayer): "attach this Aura to that
/// player". The player is not targeted by it ([CR 701.3a]): "To attach an Aura, Equipment, or
/// Fortification to an object or player means to take it from where it currently is and put it
/// onto that object or player." Several Auras go one after another in the order their player
/// chose them, so the last gets the latest timestamp (see CR 613.7e).
///
/// [CR 701.3a]: https://yawgatog.com/resources/magic-rules/#R7013a
#[cold]
#[inline(never)]
pub(crate) fn to_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    aura: Objects,
    player: Players,
) -> Result<Outcome<L>, Full> {
    let Some((auras, player)) = player_moves(run, aura, player) else {
        return Ok(Outcome::NOTHING);
    };
    let mut moved = Bitboard::EMPTY;
    for aura in run.in_picked_order(auras)? {
        let game = run.game();
        let aura = each_to_opponent::put_on_player(game, aura, player)?;
        // The next one, or an instruction after this one, may read the layer results.
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        crate::continuous::bound::settle_unmatched(game.state, game.table, game.sink)?;
        moved.insert(aura);
    }
    Ok(Outcome::acted_on(run.state(), moved))
}

/// [`Effect::ReattachAura`](vellum_card::Effect::ReattachAura): "Attach it to another permanent
/// it can enchant." The controller of the spell chooses among the permanents, other than the
/// one the Aura is on, that it could legally enchant, without targeting one
/// ([CR 701.3a]): "To attach an Aura, Equipment, or Fortification to an object or player means
/// to take it from where it currently is and put it onto that object or player." With none, the
/// Aura stays where it is, as it also does when it has left the battlefield.
///
/// [CR 701.3a]: https://yawgatog.com/resources/magic-rules/#R7013a
#[cold]
#[inline(never)]
pub(crate) fn reattach<L: Layout>(
    run: &mut Run<'_, '_, L>,
    aura: Objects,
) -> Result<Outcome<L>, Stop> {
    let Some(aura) = crate::zones::tokens::stack::sole_permanent(run, aura) else {
        return Ok(Outcome::NOTHING);
    };
    let you = run.you();
    let (game, resolution) = run.resolving();
    let (s, t) = (&*game.state, game.table);
    let host = s.object(aura).attached_to();
    let mut hosts = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if Some(slot) != host && may_enchant(s, t, aura, slot) {
            hosts.insert(slot);
        }
    }
    if hosts.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let host = choices::pick(game, resolution, you, hosts, prompt)?;
    Ok(attach_one(run, aura, host, Types::CREATURE)?)
}

/// [`Effect::Unattach`](vellum_card::Effect::Unattach): "Unattach [objects]", as reconfigure's
/// second ability says ([CR 701.3d]): "To 'unattach' an Equipment from a creature means to move
/// it away from that creature so the Equipment is on the battlefield but is not equipping
/// anything." An object attached to nothing is left as it is. The outcome is those unattached.
///
/// [CR 701.3d]: https://yawgatog.com/resources/magic-rules/#R7013d
pub(crate) fn unattach_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let mut left = run.permanents(objects);
    let game = run.game();
    before_unattaching(game.state, game.table, left)?;
    let mut moved = crate::bitboard::Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        if run.state().object(permanent.slot()).attachment().is_none() {
            continue;
        }
        unattach(run.game().state, permanent);
        moved.insert(permanent.slot());
    }
    // An instruction after this one may read the layer results of either permanent.
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    crate::continuous::bound::settle_unmatched(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(run.state(), moved))
}
