//! Builders for dealing damage, and for gaining and losing life.

use crate::DamageInstruction;
use crate::effect::{Amount, DividedTotal, Effect, Objects, OwnRecipient, Players, Recipients};
use crate::index::SpecIx;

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

/// "This deals [N] damage to any target and [M] damage to you", all as one event
/// ([`DamageInstruction::DealDamageSplit`]), so what applies to the next damage a source would deal applies
/// to both parts. Char.
pub const fn deal_damage_to_any_target_and_you<const N: u8, const M: u8>() -> Effect {
    Effect::Damage(DamageInstruction::DealDamageSplit {
        from: Objects::This,
        parts: const {
            &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(N)),
                (Recipients::Players(Players::You), Amount::Fixed(M)),
            ]
        },
    })
}

/// "This deals [N] damage to any target and [M] damage to itself", all as one event
/// ([`DamageInstruction::DealDamageSplit`]). Psionic Entity.
pub const fn deal_damage_to_any_target_and_itself<const N: u8, const M: u8>() -> Effect {
    Effect::Damage(DamageInstruction::DealDamageSplit {
        from: Objects::This,
        parts: const {
            &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(N)),
                (Recipients::Permanents(Objects::This), Amount::Fixed(M)),
            ]
        },
    })
}

/// "This deals [N] damage to target creature and [M] damage to that creature's controller", all
/// as one event ([`DamageInstruction::DealDamageSplit`]). Chandra's Outrage.
pub const fn deal_damage_to_target_and_its_controller<const N: u8, const M: u8>() -> Effect {
    const TARGET: Objects = Objects::Target(SpecIx::new(0));
    Effect::Damage(DamageInstruction::DealDamageSplit {
        from: Objects::This,
        parts: const {
            &[
                (Recipients::Permanents(TARGET), Amount::Fixed(N)),
                (
                    Recipients::Players(Players::ControllerOf(TARGET)),
                    Amount::Fixed(M),
                ),
            ]
        },
    })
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
    Effect::Damage(DamageInstruction::DealDamageUnpreventable {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Fixed(amount),
    })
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
        Effect::Damage(DamageInstruction::DealDamageFrom { from, to, amount })
    }
}

/// [`DamageInstruction::DealDamageToThemselves`]: "each [permanent] deals damage to itself equal to its power"
/// (see CR 120.2b). Every power is read before any of the damage is dealt, and all of it is dealt at
/// once, so life that one creature's lifelink gains changes neither the damage of another nor
/// whether another has lifelink. Solar Blaze.
pub const fn damage_to_themselves(objects: Objects) -> Effect {
    Effect::Damage(DamageInstruction::DealDamageToThemselves(objects))
}

/// [`DamageInstruction::DealDamageByEach`]: "each [permanent] deals [amount] damage to its controller" or
/// "... to the creature it's attached to", all of it at one time.
pub const fn damage_by_each(sources: Objects, to: OwnRecipient, amount: u8) -> Effect {
    Effect::Damage(DamageInstruction::DealDamageByEach(sources, to, amount))
}

/// [`DamageInstruction::DealDamageToPlayerOrPlaneswalker`]: "this deals [amount] damage to [player] or a
/// planeswalker that player controls". Curse of the Pierced Heart.
pub const fn deal_damage_to_player_or_planeswalker(player: Players, amount: u8) -> Effect {
    Effect::Damage(DamageInstruction::DealDamageToPlayerOrPlaneswalker {
        player,
        amount: Amount::Fixed(amount),
    })
}

/// [`DamageInstruction::DamageTargetAndCreatures`]: deal `primary` damage to target player or planeswalker
/// and `others` damage to each creature that player or that planeswalker's controller controls,
/// simultaneously.
pub const fn damage_target_and_creatures(index: SpecIx, primary: u8, others: u8) -> Effect {
    Effect::Damage(DamageInstruction::DamageTargetAndCreatures {
        index,
        primary,
        others,
    })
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
