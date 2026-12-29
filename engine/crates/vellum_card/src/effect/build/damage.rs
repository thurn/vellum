//! Builders for dealing and preventing damage, and for gaining and losing life.

use crate::Zone;
use crate::continuous::{DamageMatch, Duration, Rewrite};
use crate::counter::CounterKind;
use crate::effect::{
    Amount, DividedTotal, Effect, Follow, Objects, OwnRecipient, Players, PreventSide, Prevention,
    Recipients,
};
use crate::filter::Filter;
use crate::index::{AbilityIx, SpecIx};

/// [`Effect::DealDamage`] to players: "this deals [amount] damage to [player]".
pub const fn deal_damage_to(player: Players, amount: u8) -> Effect {
    Effect::DealDamage {
        to: Recipients::Players(player),
        amount: Amount::Fixed(amount),
    }
}

/// Deals two damage divided among one or two targets chosen for the first target spec.
pub const fn deal_two_divided() -> Effect {
    deal_divided(2)
}

/// Deals `total` damage divided among zero or one to `total` targets of the first target spec.
pub const fn deal_divided(total: u8) -> Effect {
    Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Divided {
            spec: SpecIx::new(0),
            total: DividedTotal::Fixed(total),
        },
    }
}

/// Deals X damage divided as you choose among any number of targets of the first target spec,
/// as Rolling Thunder and Aurelia's Fury do.
pub const fn deal_x_divided() -> Effect {
    Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Divided {
            spec: SpecIx::new(0),
            total: DividedTotal::X,
        },
    }
}

/// Deals X damage divided evenly, rounded down, among the targets of the first target spec, as
/// Fireball does ([`Amount::DividedEvenly`]).
pub const fn deal_x_divided_evenly() -> Effect {
    Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::DividedEvenly {
            spec: SpecIx::new(0),
            total: DividedTotal::X,
        },
    }
}

/// [`Effect::DealDamage`] to the first target, a player or a permanent: "this deals [amount]
/// damage to any target", with [`crate::TargetSpec::any_target`].
pub const fn deal_damage_to_any_target(amount: u8) -> Effect {
    Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Fixed(amount),
    }
}

/// "It deals [amount] damage to any target and the damage can't be prevented." (see CR 615.12).
pub const fn deal_unpreventable_damage_to_any_target(amount: u8) -> Effect {
    Effect::DealDamageUnpreventable {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Fixed(amount),
    }
}

/// "[from] deals [amount] damage to [to]", each source dealing
/// its own ([CR 120.2b](https://yawgatog.com/resources/magic-rules/#R1202b)): "Damage may be
/// dealt as an effect of a spell or ability."
pub const fn damage_from(from: Objects, to: &'static Recipients, amount: Amount) -> Effect {
    // The ability's own source can deal damage even after it leaves. Use the
    // instruction for which "the effect uses the object's last known information" (see CR 608.2h).
    if matches!(from, Objects::This) {
        Effect::DealDamage { to: *to, amount }
    } else {
        Effect::DealDamageFrom { from, to, amount }
    }
}

/// [`Effect::DealDamageToThemselves`]: "each [permanent] deals damage to itself equal to its power"
/// (see CR 120.2b). Every power is read before any of the damage is dealt, and all of it is dealt at
/// once, so life that one creature's lifelink gains changes neither the damage of another nor
/// whether another has lifelink. Solar Blaze.
pub const fn damage_to_themselves(objects: Objects) -> Effect {
    Effect::DealDamageToThemselves(objects)
}

/// [`Effect::DealDamageByEach`]: "each [permanent] deals [amount] damage to its controller" or
/// "... to the creature it's attached to", all of it at one time.
pub const fn damage_by_each(sources: Objects, to: OwnRecipient, amount: u8) -> Effect {
    Effect::DealDamageByEach(sources, to, amount)
}

/// [`Effect::DealDamageToPlayerOrPlaneswalker`]: "this deals [amount] damage to [player] or a
/// planeswalker that player controls". Curse of the Pierced Heart.
pub const fn deal_damage_to_player_or_planeswalker(player: Players, amount: u8) -> Effect {
    Effect::DealDamageToPlayerOrPlaneswalker {
        player,
        amount: Amount::Fixed(amount),
    }
}

/// [`Effect::DamageTargetAndCreatures`]: deal `primary` damage to target player or planeswalker
/// and `others` damage to each creature that player or that planeswalker's controller controls,
/// simultaneously.
pub const fn damage_target_and_creatures(index: SpecIx, primary: u8, others: u8) -> Effect {
    Effect::DamageTargetAndCreatures {
        index,
        primary,
        others,
    }
}

/// [`Effect::PreventDamage`] with nothing that follows when damage is prevented: the shield
/// that "prevent [damage] that would be dealt [side] [recipients] this turn" makes
/// ([CR 615.1](https://yawgatog.com/resources/magic-rules/#R6151)): "Some continuous effects
/// are prevention effects."
pub const fn prevent_damage(
    to: Recipients,
    prevention: Prevention,
    from: Option<&'static Filter>,
    side: PreventSide,
    combat_only: bool,
) -> Effect {
    Effect::PreventDamage {
        to,
        prevention,
        from,
        side,
        combat_only,
        then: None,
    }
}

/// [`Effect::PreventDamage`] of the next `n` damage to the first target, a player or a
/// permanent: "prevent the next [n] damage that would be dealt to any target this turn", with
/// [`crate::TargetSpec::any_target`].
pub const fn prevent_next_damage_to_any_target(n: u8) -> Effect {
    Effect::PreventDamage {
        to: Recipients::target(SpecIx::new(0)),
        prevention: Prevention::Next(n),
        from: None,
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// [`Effect::PreventDamage`] of the next `amount` damage that would be dealt this turn to any
/// number of targets, divided as you choose ([CR 615.1], [CR 601.2d]).
///
/// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
/// [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d
pub const fn prevent_next_damage_divided(amount: &'static Amount) -> Effect {
    Effect::PreventDamage {
        to: Recipients::target(SpecIx::new(0)),
        prevention: Prevention::NextAmount(amount),
        from: None,
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// [`Effect::PreventDamage`] of the next `n` damage that would be dealt to `to` this turn:
/// "prevent the next [n] damage that would be dealt to [recipients] this turn".
pub const fn prevent_next_damage(to: Recipients, n: u8) -> Effect {
    Effect::PreventDamage {
        to,
        prevention: Prevention::Next(n),
        from: None,
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// [`Effect::PreventDamage`] of the next damage a source of the controller's choice that
/// `filter` accepts would deal to `players`: "the next time a red source of your choice would
/// deal damage to you this turn, prevent that damage".
pub const fn prevent_next_damage_from_chosen_source(
    players: Players,
    filter: &'static Filter,
) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Players(players),
        prevention: Prevention::NextTime,
        from: Some(filter),
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// [`prevent_next_damage_from_chosen_source`] to you with "When damage is prevented this way,
/// [effect]" ([`Effect::PreventDamage`]'s `then`), as New Way Forward says. `then` is the index
/// of a [`crate::Trigger::REFLEXIVE`] ability of the face (see [CR 603.12]): "“when [something
/// happens] this way.”" It triggers as the shield prevents the damage, carries the amount
/// prevented ([`Amount::Carried`]), and its "that source's controller" is
/// [`Players::ThatPlayer`]. The ability waits with the delayed ones until then, and is gone
/// with the shield at end of turn. Damage that can't be prevented never triggers it.
///
/// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
pub const fn prevent_next_damage_then(filter: &'static Filter, then: u8) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Players(Players::You),
        prevention: Prevention::NextTime,
        from: Some(filter),
        side: PreventSide::To,
        combat_only: false,
        then: Some(AbilityIx::new(then)),
    }
}

/// "The next time a source of your choice would deal damage to you this turn, prevent that damage. If
/// damage is prevented this way, [this spell] deals that much damage to that source's controller", as
/// Deflecting Palm says. The source is chosen as the spell resolves and is no target. The spell deals
/// the damage right after the prevention, with no trigger and no use of the stack ([CR 615.5]): "The
/// prevention takes place at the time the original event would have happened; the rest of the effect
/// takes place immediately afterward." It is dealt to whoever controls the source as the source would
/// deal its damage. Damage that can't be prevented leaves the shield as it was, and deals nothing.
/// [`prevent_next_damage_then`] is the wording with "when", whose ability uses the stack.
///
/// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
pub const fn prevent_next_to_you_and_damage_controller() -> Effect {
    Effect::PreventDamage {
        to: Recipients::Players(Players::You),
        prevention: Prevention::NextTimeDealtBack,
        from: Some(&Filter::Any),
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// "The next time a source of your choice would deal damage to you this turn, prevent that
/// damage. You gain life equal to the damage prevented this way." `then` is the place on the
/// face of the ability written
/// `Ability::replacing(&Replacement::IF_PREVENTED).effect(&Effect::GainLife { player: Players::You, amount: Amount::Carried })`.
/// The player who made the shield gains that much life in the same damage event (see [CR 615.5]).
/// Damage that can't be prevented leaves the shield as it was. Intervention Pact.
///
/// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
pub const fn prevent_next_from_chosen_source_then(then: u8) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Players(Players::You),
        prevention: Prevention::NextTime,
        from: Some(&Filter::Any),
        side: PreventSide::To,
        combat_only: false,
        then: Some(AbilityIx::new(then)),
    }
}

/// [`Effect::PreventDamage`] of the next combat damage a creature would deal to players this
/// combat, with an additional effect: "the next time target creature would deal
/// combat damage to one or more players this combat, prevent that damage. If damage is prevented
/// this way, [effect]". `then` is the place on the face of the ability with that effect, written
/// `Ability::replacing(&Replacement::IF_PREVENTED).effect(...)`. The player whose ability made
/// the shield carries it out right after the damage would have been dealt, with no trigger and
/// no use of the stack, and [`Amount::Carried`] in it is the amount prevented. Damage that can't
/// be prevented leaves the shield as it was. Ria Ivor, Bane of Bladehold.
/// The timing of the additional effect is that of CR 615.5.
pub const fn prevent_next_combat_damage_to_players(creature: Objects, then: u8) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Permanents(creature),
        prevention: Prevention::NextTimeThisCombat,
        from: None,
        side: PreventSide::ByToPlayers,
        combat_only: true,
        then: Some(AbilityIx::new(then)),
    }
}

/// "Prevent the next X damage that would be dealt to target creature this turn, where X is
/// [amount]. If damage is prevented this way, [this spell] deals that much damage to any target",
/// as Acolyte's Reward says. The spell has two targets, the creature and then the "any target"
/// ([`crate::TargetSpec::any_target`]). `then` is the place on the face of the ability
/// [`deals_prevented_damage`]. The shield prevents damage as often as it takes to use it up, and
/// each time the spell deals as much to its second target right afterward, asking nothing (see
/// CR 615.5). A second target that was illegal as the spell resolved, or that has left since, is
/// dealt none, and the damage is prevented all the same.
pub const fn prevent_next_amount_then(amount: &'static Amount, then: u8) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
        prevention: Prevention::NextAmount(amount),
        from: None,
        side: PreventSide::To,
        combat_only: false,
        then: Some(AbilityIx::new(then)),
    }
}

/// "Deals that much damage to any target", of a spell whose second target that is: the effect of
/// the ability that [`prevent_next_amount_then`] names, written
/// `Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage())`.
pub const fn deals_prevented_damage() -> Effect {
    Effect::DealDamage {
        to: Recipients::target(SpecIx::new(1)),
        amount: Amount::Carried,
    }
}

/// "Prevent the next X damage that would be dealt to you and/or permanents you control this turn. If
/// damage is prevented this way, [this spell] deals that much damage to any target", as Divine
/// Deflection says, with `amount` as X. You and your permanents share one shield, which damage to
/// any of them uses up, and it covers a permanent that you come to control after it begins (see
/// CR 611.2c). The spell has one target, the "any target" ([`crate::TargetSpec::any_target`]), and
/// `then` is the place on the face of the ability [`deals_prevented_damage_to_target`]. The rest is
/// as for [`prevent_next_amount_then`].
pub const fn prevent_next_amount_to_yours_then(amount: &'static Amount, then: u8) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Both(
            Players::You,
            Objects::All {
                zone: crate::Zone::Battlefield,
                filter: crate::Filter::Whose(&Players::You),
            },
        ),
        prevention: Prevention::NextAmount(amount),
        from: None,
        side: PreventSide::To,
        combat_only: false,
        then: Some(AbilityIx::new(then)),
    }
}

/// "Prevent the next [amount] damage that a source of your choice would deal to you and/or permanents
/// you control this turn. If damage is prevented this way, [this spell] deals that much damage to any
/// target", as Refraction Trap says. The controller chooses one source as the spell resolves, which
/// is no target (see CR 609.7a), and damage from any other is dealt as usual. A permanent spell that
/// was chosen is still the source once it is a permanent (see CR 400.7c). The rest is as for
/// [`prevent_next_amount_to_yours_then`]: one shield, one target, and `then` the place on the face of
/// [`deals_prevented_damage_to_target`], which must be the only ability of the card that deals
/// prevented damage.
pub const fn prevent_next_to_yours_from_chosen_source_then(amount: u8, then: u8) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Both(
            Players::You,
            Objects::All {
                zone: crate::Zone::Battlefield,
                filter: Filter::Whose(&Players::You),
            },
        ),
        prevention: Prevention::Next(amount),
        from: Some(&Filter::Any),
        side: PreventSide::To,
        combat_only: false,
        then: Some(AbilityIx::new(then)),
    }
}

/// [`deals_prevented_damage`] of a spell whose only target is the "any target": the effect of the
/// ability that [`prevent_next_amount_to_yours_then`] names.
pub const fn deals_prevented_damage_to_target() -> Effect {
    Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Carried,
    }
}

/// "The next time target creature would deal damage this turn, prevent that damage. You gain life
/// equal to the damage prevented this way", for [`Prevention::NextTime`], or "Prevent all damage
/// target spell would deal this turn. You gain life equal to the damage prevented this way", for
/// [`Prevention::All`]. The spell has one target, that creature or spell, and `then` is the place on
/// the face of the ability `Ability::replacing(&Replacement::IF_PREVENTED)` with the effect
/// [`gain_prevented_life`]. All that the target deals at one time, to however many recipients, is
/// prevented together and gives life once, right after the damage would have been dealt (see
/// CR 615.5). A permanent spell is still the source once it is a permanent (see CR 400.7c), and so
/// is a creature that was sacrificed to deal its damage. Awe Strike, Hallow.
pub const fn prevent_damage_by_target_then(prevention: Prevention, then: u8) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
        prevention,
        from: None,
        side: PreventSide::By,
        combat_only: false,
        then: Some(AbilityIx::new(then)),
    }
}

/// "You gain life equal to the damage prevented this way": the effect of the ability that
/// [`prevent_damage_by_target_then`] and [`prevent_next_from_chosen_source_then`] name.
pub const fn gain_prevented_life() -> Effect {
    Effect::GainLife {
        player: Players::You,
        amount: Amount::Carried,
    }
}

/// "Prevent the next [amount] damage that would be dealt to target creature this turn. For each 1
/// damage prevented this way, put a +1/+1 counter on that creature." The spell has one target, the
/// creature, and `then` is the place on the face of the ability
/// `Ability::replacing(&Replacement::IF_PREVENTED)` with the effect [`counters_for_prevented`]. The
/// counters go on right after the rest of the damage is dealt (see CR 615.5) and before state-based
/// actions are checked, each time the shield prevents some. Test of Faith.
pub const fn prevent_next_to_target_then(amount: u8, then: u8) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
        prevention: Prevention::Next(amount),
        from: None,
        side: PreventSide::To,
        combat_only: false,
        then: Some(AbilityIx::new(then)),
    }
}

/// "For each 1 damage prevented this way, put a [kind] counter on that creature": the effect of the
/// ability that [`prevent_next_to_target_then`] names.
pub const fn counters_for_prevented(kind: CounterKind) -> Effect {
    Effect::AddCounters {
        objects: Objects::Carried,
        kind,
        count: Amount::Carried,
    }
}

/// "The next [amount] damage that a source of your choice would deal to you and/or permanents you
/// control this turn is dealt to any target instead" ([`Rewrite::RedirectNext`]), as Harm's Way
/// says. The spell has one target, the "any target" ([`crate::TargetSpec::any_target`]). The source
/// is chosen as the spell resolves and is no target ([CR 609.7a]): "The source is chosen when the
/// effect is created." You and your permanents share the amount, and it covers a permanent that
/// you come to control after it begins (see CR 611.2c). It prevents nothing, so damage that can't
/// be prevented is dealt to the target too.
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
pub const fn redirect_next_to_any_target(amount: u8) -> Effect {
    const TO_YOURS: &DamageMatch = &DamageMatch {
        source: Filter::Any,
        to: Some(Recipients::Both(
            Players::You,
            Objects::All {
                zone: crate::Zone::Battlefield,
                filter: Filter::Whose(&Players::You),
            },
        )),
        combat: None,
    };
    Effect::ReplaceDamage {
        matching: TO_YOURS,
        rewrite: Rewrite::RedirectNext {
            amount: crate::RedirectedAmount::Fixed(amount),
            to: Recipients::target(SpecIx::new(0)),
            choose_source: true,
        },
        duration: Duration::EndOfTurn,
    }
}

/// "The next [amount] damage that would be dealt to this creature this turn is dealt to [to]
/// instead" ([`Rewrite::RedirectNext`]), as Zealous Inquisitor says of a target creature: damage
/// from any source, combat or not. Nothing is asked. It prevents nothing, so damage that can't be
/// prevented is dealt to `to` too.
pub const fn redirect_next_from_this(amount: u8, to: Objects) -> Effect {
    const TO_THIS: &DamageMatch = &DamageMatch {
        source: Filter::Any,
        to: Some(Recipients::Permanents(Objects::This)),
        combat: None,
    };
    Effect::ReplaceDamage {
        matching: TO_THIS,
        rewrite: Rewrite::RedirectNext {
            amount: crate::RedirectedAmount::Fixed(amount),
            to: Recipients::Permanents(to),
            choose_source: false,
        },
        duration: Duration::EndOfTurn,
    }
}

/// "The next time a source of your choice would deal damage to you this turn, that damage is dealt
/// to [to] instead" ([`Rewrite::RedirectNextEvent`]), as Beacon of Destiny says. The source is chosen
/// as the ability resolves ([CR 609.7a]): "The source is chosen when the effect is created."
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
pub const fn redirect_next_event_from_chosen_source(to: Recipients) -> Effect {
    redirect_next_event(
        &DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Players(Players::You)),
            combat: None,
        },
        to,
        true,
    )
}

/// "The next time damage would be dealt to this creature and/or you this turn, that damage is dealt
/// to any target instead" ([`Rewrite::RedirectNextEvent`]), as Glarecaster says, with
/// [`crate::TargetSpec::any_target`]. All the damage dealt at that time to either is dealt to the
/// target, whichever sources deal it.
pub const fn redirect_next_event_to_any_target() -> Effect {
    redirect_next_event(
        &DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Both(Players::You, Objects::This)),
            combat: None,
        },
        Recipients::target(SpecIx::new(0)),
        false,
    )
}

/// "The next time this creature would deal combat damage this turn, it deals that damage to [to]
/// instead" ([`Rewrite::RedirectNextEvent`]), as Goblin Psychopath says, whatever it would be dealt
/// to and however it was divided.
pub const fn redirect_next_combat_damage_by_this(to: Recipients) -> Effect {
    redirect_next_event(
        &DamageMatch {
            source: Filter::OneOf(&Objects::This),
            to: None,
            combat: Some(true),
        },
        to,
        false,
    )
}

const fn redirect_next_event(
    matching: &'static DamageMatch,
    to: Recipients,
    choose_source: bool,
) -> Effect {
    Effect::ReplaceDamage {
        matching,
        rewrite: Rewrite::RedirectNextEvent { to, choose_source },
        duration: Duration::EndOfTurn,
    }
}

/// "The next time a creature of the chosen type would deal damage to you this turn, prevent that
/// damage" ([`Prevention::NextTimeFromSources`]), of the permanents that `sources` accepts as they
/// would deal damage. No source is chosen: the first to deal damage uses the shield up.
pub const fn prevent_next_time_from(sources: &'static Filter) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Players(Players::You),
        prevention: Prevention::NextTimeFromSources,
        from: Some(sources),
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// "All damage that would be dealt this turn to [from] by a source of your choice is dealt to
/// [to] instead" ([`Rewrite::RedirectAllFrom`]), as Kor Dirge says. The source is chosen as the
/// spell or ability resolves and is no target ([CR 609.7a]): "The source is chosen when the effect is
/// created." Every damage event that source would deal to `from` this turn is dealt to `to`
/// instead, combat or not, and it is no prevention, so damage that can't be prevented is
/// redirected too.
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
pub const fn redirect_all_from_chosen_source(from: Objects, to: Objects) -> Effect {
    Effect::ReplaceDamage {
        matching: any_damage_to_target(from),
        rewrite: Rewrite::RedirectAllFrom { to },
        duration: Duration::EndOfTurn,
    }
}

/// Any damage to the permanent `target` names, which is one of the first four targets.
const fn any_damage_to_target(target: Objects) -> &'static DamageMatch {
    const fn to(spec: u8) -> DamageMatch {
        DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(Objects::Target(SpecIx::new(spec)))),
            combat: None,
        }
    }
    const TO_TARGET: [DamageMatch; 4] = [to(0), to(1), to(2), to(3)];
    let Objects::Target(ix) = target else {
        panic!("the damage is to a target permanent");
    };
    &TO_TARGET[ix.index()]
}

/// "The next time damage would be dealt to [target] this turn, destroy that creature instead"
/// ([`Rewrite::DestroyInsteadOnce`]), as Kill-Suit Cultist says. It is no prevention, so it replaces
/// damage that can't be prevented too, and as no damage is dealt, nothing that asks for damage finds
/// any. The creature can be regenerated, and one with indestructible stays, though the damage is
/// still not dealt. Of the damage that several sources would deal to it at one time, that of one
/// source is replaced.
pub const fn destroy_instead_of_next_damage(target: Objects) -> Effect {
    Effect::ReplaceDamage {
        matching: any_damage_to_target(target),
        rewrite: Rewrite::DestroyInsteadOnce,
        duration: Duration::EndOfTurn,
    }
}

/// "Prevent all combat damage that would be dealt to players this turn", as Commencement of
/// Festivities says: a shield on each player. Damage to permanents, planeswalkers among them, and
/// damage that isn't combat damage are dealt as usual.
pub const fn prevent_combat_to_players() -> Effect {
    prevent_damage(
        Recipients::Players(Players::EachPlayer),
        Prevention::All,
        None,
        PreventSide::To,
        true,
    )
}

/// "Prevent all damage that would be dealt to [recipients] this turn by a source of your choice",
/// as Consulate Surveillance says. The controller chooses one source as this resolves, which is no
/// target, and every damage that source would deal to `to` this turn is prevented. Another source
/// with the same name is not covered, nor is the chosen one once it has left and come back.
/// [`prevent_next_damage_from_chosen_source`] is used up by the first damage it prevents.
pub const fn prevent_all_from_chosen_source(to: Recipients) -> Effect {
    prevent_damage(
        to,
        Prevention::All,
        Some(&Filter::Any),
        PreventSide::To,
        false,
    )
}

/// Prevents all combat damage that would be dealt to, by, or to and by the named permanents
/// this turn.
pub const fn prevent_all_combat_damage(permanents: Objects, side: PreventSide) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Permanents(permanents),
        prevention: Prevention::All,
        from: None,
        side,
        combat_only: true,
        then: None,
    }
}

/// [`Effect::PreventDamage`] of all damage to permanents: "prevent all damage that would be
/// dealt to [permanents] this turn". Permanents a filter names are those it accepts as the
/// damage would be dealt, so one that arrives later in the turn is covered ([CR 611.2c]): "A
/// continuous effect generated by the resolution of a spell or ability that doesn't modify the
/// characteristics or change the controller of any objects modifies the rules of the game, so
/// it can affect objects that weren't affected when that continuous effect began." Summon:
/// Alexander.
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
pub const fn prevent_all_damage(permanents: Objects) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Permanents(permanents),
        prevention: Prevention::All,
        from: None,
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// "Prevent all damage that would be dealt to [target] this turn. For each 1 damage prevented this
/// way, put a [kind] counter on that creature" ([`Prevention::AllThen`]), as Brace for Impact says.
/// The counters are put each time damage is prevented, in one go for all the damage dealt at that
/// time (see CR 615.5), and none for damage that can't be prevented.
pub const fn prevent_all_damage_for_counters(target: Objects, kind: CounterKind) -> Effect {
    prevent_damage(
        Recipients::Permanents(target),
        Prevention::AllThen(Follow::Counters(kind)),
        None,
        PreventSide::To,
        false,
    )
}

/// "Prevent all damage that would be dealt by [permanents] this turn. You gain life equal to the
/// damage prevented this way" ([`Prevention::AllThen`]), as Chant of Vitu-Ghazi says of creatures.
/// `from` is read each time damage would be dealt, so it covers a permanent that arrives later (see
/// CR 611.2c), and one that has left is read as it last existed. A creature spell or a creature card
/// in another zone is no creature (see CR 109.2). You gain life each time damage is prevented, once
/// for all the damage dealt at that time.
pub const fn prevent_all_damage_by_and_gain_life(from: Filter) -> Effect {
    prevent_damage(
        Recipients::Permanents(Objects::All {
            zone: Zone::Battlefield,
            filter: from,
        }),
        Prevention::AllThen(Follow::GainLife),
        None,
        PreventSide::By,
        false,
    )
}

/// "Prevent all damage that would be dealt to [recipient] by [source] this turn"
/// ([`Prevention::AllFrom`]), as Stonewise Fortifier says. Both identities are captured when the
/// shield is created (see [CR 615.1a]), so it prevents repeated combat and noncombat hits from
/// that source to that recipient only, never damage from another source or after either changes
/// zones.
///
/// [CR 615.1a]: https://yawgatog.com/resources/magic-rules/#R6151a
pub const fn prevent_from_to(source: Objects, recipient: Objects) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Permanents(recipient),
        prevention: Prevention::AllFrom(source),
        from: None,
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// "Prevent all damage that would be dealt to you and [permanents] this turn by [sources]"
/// ([`Prevention::AllFromSources`]), as Eerie Interference says. Nothing is chosen: `sources` is
/// read each time a source would deal damage, so it covers one that arrives later, as
/// [`prevent_all_damage`] does a permanent. "Creatures" without the word "source" or "spell" means
/// permanents ([CR 109.2]): "a permanent of that card type or subtype on the battlefield." One that
/// has left is read as it last existed there.
///
/// [CR 109.2]: https://yawgatog.com/resources/magic-rules/#R1092
pub const fn prevent_all_damage_by(permanents: Objects, sources: &'static Filter) -> Effect {
    Effect::PreventDamage {
        to: Recipients::Both(Players::You, permanents),
        prevention: Prevention::AllFromSources,
        from: Some(sources),
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// "Prevent all damage that [sources] would deal to [recipients] this turn"
/// ([`Prevention::AllFromAnySource`]), as Surge of Salvation says of black and red sources. As in
/// [`prevent_all_damage_by`], nothing is chosen and `sources` is read each time a source would deal
/// damage, but any source counts, such as a red instant, and not permanents alone (see CR 609.7).
/// A permanent that has left is read as it last existed on the battlefield.
///
/// With [`Filter::Chosen`] of a color it is "by sources of the color of your choice", to a target:
/// the controller chooses the color as this resolves, unless an instruction before it chose one,
/// and the shield keeps that color. A source's colors are read as it would deal damage. Avacyn,
/// Guardian Angel.
pub const fn prevent_all_damage_from(sources: &'static Filter, to: Recipients) -> Effect {
    Effect::PreventDamage {
        to,
        prevention: Prevention::AllFromAnySource,
        from: Some(sources),
        side: PreventSide::To,
        combat_only: false,
        then: None,
    }
}

/// "Prevent all combat damage that would be dealt to you this combat"
/// ([`Prevention::AllThisCombat`]): a later combat phase of the turn is not covered. Damage to
/// planeswalkers you control is dealt as usual. Suppressor Skyguard.
pub const fn prevent_combat_damage_to_you_this_combat() -> Effect {
    prevent_damage(
        Recipients::Players(Players::You),
        Prevention::AllThisCombat,
        None,
        PreventSide::To,
        true,
    )
}

/// "Until your next turn, prevent all damage [permanent] would deal" (`side`
/// [`PreventSide::By`]), or that would be dealt to it. The shield
/// ([`Prevention::AllUntilYourNextTurn`], [CR 615.1]) outlasts both the turn and the ability's
/// source.
///
/// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
pub const fn prevent_all_damage_until_your_next_turn(to: Recipients, side: PreventSide) -> Effect {
    Effect::PreventDamage {
        to,
        prevention: Prevention::AllUntilYourNextTurn,
        from: None,
        side,
        combat_only: false,
        then: None,
    }
}

/// "Prevent all damage that would be dealt by [permanent] for as long as [this permanent] remains
/// on the battlefield" (`side` [`PreventSide::By`]), or that would be dealt to it
/// ([`Prevention::AllWhileSourceRemains`], [CR 611.2b]). The shield never starts if the source of
/// the ability has left before it resolves. Old Fat Spider Can't See Me.
///
/// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
pub const fn prevent_all_damage_while_source_remains(to: Recipients, side: PreventSide) -> Effect {
    Effect::PreventDamage {
        to,
        prevention: Prevention::AllWhileSourceRemains,
        from: None,
        side,
        combat_only: false,
        then: None,
    }
}

/// [`Effect::GainLife`]: "[player] gains [amount] life" ([CR 119.3]): "If an effect causes a
/// player to gain life or lose life, that player's life total is adjusted accordingly."
///
/// [CR 119.3]: https://yawgatog.com/resources/magic-rules/#R1193
pub const fn gain_life(player: Players, amount: u8) -> Effect {
    Effect::GainLife {
        player,
        amount: Amount::Fixed(amount),
    }
}

/// [`Effect::LoseLife`]: "[player] loses [amount] life".
pub const fn lose_life(player: Players, amount: u8) -> Effect {
    Effect::LoseLife {
        player,
        amount: Amount::Fixed(amount),
    }
}

/// [`Effect::SetLife`]: "[player]'s life total becomes [amount]" ([CR 119.5]): "If an effect sets
/// a player's life total to a specific number, the player gains or loses the necessary amount
/// of life to end up with the new total." So other cards see a gain or a loss of the difference,
/// and a player who can't gain life keeps a lower total. The Endstone says it of half your
/// starting life total.
///
/// [CR 119.5]: https://yawgatog.com/resources/magic-rules/#R1195
pub const fn set_life(player: Players, to: Amount) -> Effect {
    Effect::SetLife { player, to }
}

/// [`Effect::Fight`]: "[first] fights [second]"
/// ([CR 701.14a](https://yawgatog.com/resources/magic-rules/#R70114a)): "Each of those creatures
/// deals damage equal to its power to the other creature." Prey Upon and Kraul Harpooner use it.
pub const fn fight(first: Objects, second: Objects) -> Effect {
    Effect::Fight(first, second)
}

/// [`Effect::MutualDamage`]: "[first] and [second] each deal damage equal to their [stat] to the
/// other", as Grim Contest says. Both numbers are read before either is dealt damage and the two
/// are dealt at once (see CR 120.4), so damage changes neither. If either side names no creature
/// on the battlefield, as an illegal target does not (see CR 608.2b), neither deals damage.
/// This is no fight: nothing that triggers on fighting triggers.
pub const fn mutual_damage(first: Objects, second: Objects, stat: crate::Stat) -> Effect {
    Effect::MutualDamage {
        first,
        second,
        stat,
    }
}
