//! The full rules of the variants of [`Governed`] that make attacking or blocking
//! cost something, one section for each variant. The module holds no code.
//!
//! # `AttackCost`
//!
//! "Creatures can't attack you unless" they pay for it.
//!
//! "Creatures can't attack you unless their controller pays [cost] for each creature they
//! control that's attacking you": a cost to attack the players it applies to, paid once
//! for each creature attacking them ([CR 508.1h]): "If any of the chosen creatures require
//! paying costs to attack, or if any optional costs to attack were chosen, the active
//! player determines the total cost to attack." A requirement to attack that only paying
//! it could obey need not be ([CR 508.1d]): "If a creature can't attack unless a player
//! pays a cost, that player is not required to pay that cost". Made with
//! [`When::AsUsual`] for "you".
//!
//! # `AttackCostBy`
//!
//! [`Governed::AttackCost`] of {X} generic mana, X the amount as it is when the total cost to
//! attack is determined.
//!
//! "Creatures can't attack you unless their controller pays {X} for each creature they control
//! that's attacking you, where X is [amount]": [`Governed::AttackCost`] of that much generic mana.
//! The amount is read of the permanent that says it as the total cost to attack is determined, and
//! what is owed doesn't change afterwards ([CR 508.1h]): "Once the total cost is determined, it
//! becomes “locked in.”" An amount of 0 costs nothing, and attacking a planeswalker or a battle
//! costs nothing. Two permanents that say it each add their amount. Made with [`When::AsUsual`] for
//! "you" by a static ability of a permanent. Collective Restraint.
//!
//! # `AttackCostWithPlaneswalkers`
//!
//! "Creatures can't attack you or planeswalkers you control unless their controller pays [cost]
//! for each of those creatures": [`Governed::AttackCost`], owed too for each creature that
//! attacks a planeswalker the player controls ([CR 508.1h]): "If any of the chosen creatures
//! require paying costs to attack, or if any optional costs to attack were chosen, the active
//! player determines the total cost to attack." Attacking a battle costs nothing. Made with
//! [`When::AsUsual`] for "you", as Archangel of Tithes says it while it is untapped.
//!
//! # `AttackCostAnywhereBy`
//!
//! "Creatures can't attack unless their controller pays that much for each attacking creature they
//! control".
//!
//! "This turn, creatures can't attack unless their controller pays {X} for each attacking creature
//! they control": a cost of the amount in generic mana for each creature that attacks, whatever
//! player, planeswalker or battle it attacks ([CR 508.1h]). Only a resolving effect starts it, for
//! each player, whose creatures owe it, the player who controlled the effect among them. The amount
//! is worked out as the effect begins (see CR 608.2h), and creatures that arrive later owe it too.
//! Several of them add up, an amount of 0 costs nothing, and no requirement makes a player pay
//! ([CR 508.1d]). Made with [`When::AsUsual`]. War Tax.
//!
//! # `AttackTaxPerCounter`
//!
//! Pay separately for each attacker, by its own counters.
//!
//! "Each creature with one or more counters on it can't attack you or planeswalkers you control
//! unless its controller pays {X}, where X is the number of counters on that creature": a cost to
//! attack the player it applies to or a planeswalker they control, found apart for each attacker
//! from the counters of every kind on that attacker ([CR 508.1h]): "If any of the chosen creatures
//! require paying costs to attack, or if any optional costs to attack were chosen, the active
//! player determines the total cost to attack." A creature with no counter pays nothing, and
//! attacking a battle costs nothing. As with [`Governed::AttackCost`], no requirement makes a
//! player pay it ([CR 508.1d]). Made with [`When::AsUsual`] for "you" by a static ability of a
//! permanent, and two of them each ask for the whole cost. Nils, Discipline Enforcer.
//!
//! # `WalkerAttackTax`
//!
//! "Creatures can't attack planeswalkers you control unless their controller pays" that much
//! generic mana for each.
//!
//! "Creatures can't attack planeswalkers you control unless their controller pays {1} for each
//! creature they control that's attacking a planeswalker you control": a cost of that much generic
//! mana for each creature that attacks a planeswalker of the player it applies to ([CR 508.1h]).
//! Attacking the player or a battle they protect costs nothing, so a creature that must attack
//! still has to where it can attack one of those, and no requirement makes a player pay
//! ([CR 508.1d]). Each permanent that says it adds its cost, for the player who controls that
//! permanent as attackers are declared. Made with [`When::AsUsual`] for "you" by a static ability of
//! a permanent. Onakke Oathkeeper.
//!
//! # `AttackLifeCost`
//!
//! Charge this much life per attacking creature against you or the specified planeswalkers.
//!
//! "Creatures can't attack you or planeswalkers you control unless their controller pays 2 life
//! for each of those creatures": a cost of that much life for each creature that attacks the player
//! it applies to or one of the `defended` planeswalkers, which are the planeswalkers that player
//! controls ([CR 508.1h]): "Costs may include paying mana, tapping permanents, sacrificing
//! permanents, discarding cards, and so on." A player can't pay more life than they have
//! (CR 119.4), so they can't attack with more creatures than they have the life for. Attacking
//! another player or a battle costs nothing, and no requirement makes a player pay ([CR 508.1d]).
//! Made with [`When::AsUsual`] for "you". Several of them add up. Sivitri, Dragon Master.
//!
//! # `AttackCostPart`
//!
//! "[Creatures] can't attack unless you [pay `cost`]".
//!
//! "This creature can't attack unless you return an enchantment you control to its owner's
//! hand.": a cost to attack that is not mana, which the creature's controller pays once for
//! each such creature they attack with, whatever it attacks ([CR 508.1h]): "Costs may include
//! paying mana, tapping permanents, sacrificing permanents, discarding cards, and so on." The
//! cost is one that [`crate::CostPart::paid_to_attack`] accepts: a number of permanents the
//! player controls, returned, sacrificed or tapped, and one that is tapped is never a creature that
//! is attacking or blocking. A creature whose cost can't be paid beside those of
//! the attackers already chosen can't be chosen, and a requirement to attack doesn't make a
//! player pay ([CR 508.1d]). Made with [`When::AsUsual`] for "you" by a static ability about
//! [`Objects::This`]. Floodtide Serpent.
//!
//! "Green creatures can't attack unless their controller sacrifices a land of their choice for each
//! green creature they control that's attacking.": of the permanents a filter accepts
//! ([`Objects::All`]), whoever controls them. The player who controls the attacker pays, not the one
//! who controls the permanent that says it, and two such permanents make two costs. Flooded
//! Woodlands.
//!
//! # `AttackOrBlockCostPart`
//!
//! "This creature can't attack or block unless you pay this cost".
//!
//! "This creature can't attack or block unless you tap an untapped creature you control not
//! declared as an attacking or blocking creature this combat": [`Governed::AttackCostPart`] of the
//! creature with the ability, owed as it is declared as a blocker too ([CR 509.1d]). A creature
//! whose cost can't be paid beside those of the blockers already chosen can't be chosen, nor can
//! one that would have to pay for them, and a requirement to block doesn't make a player pay
//! ([CR 509.1c]). Made with [`When::AsUsual`] for "you" by a static ability. Hollow Warrior.
//!
//! # `BlockCost`
//!
//! "Creatures can't block unless their controller pays [cost] for each of those creatures": a
//! cost to block, paid once for each creature that blocks, however many attackers it blocks
//! ([CR 509.1d]): "If any of the chosen creatures require paying costs to block, the
//! defending player determines the total cost to block." A requirement to block need not be
//! obeyed by paying it ([CR 509.1c]): "If a creature can't block unless a player pays a cost,
//! that player is not required to pay that cost". Made with [`When::AsUsual`] for each player,
//! as Archangel of Tithes says it while it is attacking. The cost can include generic mana and
//! single colored or colorless symbols.
//!
//! # `BlockCostAgainst`
//!
//! "These can't block a matching creature unless you pay this cost."
//!
//! "These can't block a matching creature unless you pay this cost": a cost to block that each of
//! `blockers` owes once if it blocks an attacker that `attackers` accepts, however many of those it
//! blocks ([CR 509.1d]). The controller of the blocking creature pays. The cost is one that
//! [`crate::CostPart::paid_to_block`] accepts: an amount of life, which no player can pay with less
//! life than that (see CR 119.4), or an amount of generic mana. What the attackers are, such as their
//! power, is read as blockers are declared. A requirement to block need not be obeyed by paying
//! ([CR 509.1c]). Each permanent that says it adds its own cost. Made with [`When::AsUsual`] for
//! "you", whom both filters are read for, by a static ability about [`Objects::This`],
//! [`Objects::AttachedTo`] or the creatures a filter accepts. Hipparion, Heat Wave.
//!
//! # `AttackCostOn`
//!
//! "These can't attack unless their controller pays this cost."
//!
//! "These can't attack unless their controller pays this cost":
//! [`CombatCostOn`](super::Governed::CombatCostOn) of attacking alone, so the creature blocks for
//! free ([CR 508.1h]). It is paid with the other costs to attack, for each combat the creature
//! attacks in. Made with [`When::AsUsual`] for "you" by a static ability about [`Objects::This`] or
//! [`Objects::AttachedTo`]. Brainwash.
//!
//! # `BlockCostBy`
//!
//! "Creatures can't block unless their controller pays that much for each blocking creature they
//! control", in generic mana.
//!
//! "This turn, creatures can't block unless their controller pays {X} for each blocking creature they
//! control": [`Governed::BlockCost`] of that much generic mana, which only a resolved spell or ability
//! says, for each player. The amount is read once, as the effect begins (see CR 608.2h), and an effect
//! that began with 0 asks for no mana, though no requirement makes a creature block then either, as
//! nobody has to pay a cost to block (see CR 509.1c). The amounts of several effects add up, and the
//! cost is for creatures that arrive later too. War Cadence.
//!
//! # `CombatCostOn`
//!
//! "[Objects] can't attack or block unless its controller pays [cost]": a cost paid once for
//! each matching creature declared as an attacker (whatever it attacks, including a
//! planeswalker or battle) or as a blocker ([CR 508.1h], [CR 509.1d]). Creatures put onto the
//! battlefield attacking are not declared and pay nothing. Requirements to attack or block
//! with that creature are waived because a player cannot be forced to pay a cost to satisfy
//! them ([CR 508.1d], [CR 509.1c]). Made with [`When::AsUsual`] for "you" with
//! [`Objects::AttachedTo`], as Oppressive Rays says, or with [`Objects::This`] for "unless you
//! pay [cost]", as Qal Sisma Behemoth says.
//!
//! # `CombatCostOnBy`
//!
//! [`Governed::CombatCostOn`] of that much generic mana.
//!
//! [`CombatCostOn`](super::Governed::CombatCostOn) of an amount of generic mana that is counted:
//! "This creature can't attack or block unless you pay {1} for each +1/+1 counter on it." The
//! amount is read as attackers or blockers are declared, for the permanent with the ability and
//! its controller ([CR 508.1h]: "If any of the chosen creatures require paying costs to attack,
//! ... the active player determines the total cost to attack."). While it is 0 there is nothing
//! to pay, and a requirement to attack or block holds. Only a static ability says it. Myr
//! Prototype.
//!
//! # `AttackCostWithPlaneswalkersBy`
//!
//! [`Governed::AttackCostWithPlaneswalkers`] of {X} generic mana, X the amount as it is when the
//! cost is found: "unless their controller pays {X} for each of those creatures".
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d

// The names that the sections link to.
#[cfg(doc)]
use super::{GOADED, Governed, Group, When};
#[cfg(doc)]
use crate::effect::{Objects, Players};
