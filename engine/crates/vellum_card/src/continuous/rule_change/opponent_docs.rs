//! Documentation for opponent-controlled rule restrictions, bans on targeting and hexproof bypasses
//! ([`super::Governed`]).
//!
//! # `PlayFromHandOf`
//!
//! "You may play lands and cast spells from [opponent]'s hand".
//!
//! "You may play lands and cast spells from that player's hand this turn." ([CR 601.3]): "A player
//! can begin to cast a spell only if a rule or effect allows that player to cast it and no rule or
//! effect prohibits that player from casting it." Made with [`crate::When::AsUsual`] for "you", by a
//! resolved effect alone, which keeps the opponent it chose. Every card in that hand counts, one
//! drawn later too, at the time and for the costs it could be played from the player's own hand. A
//! land takes one of the player's land plays. No ability of a card there can be activated, since
//! only the card's owner could. Sen Triplets.
//!
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//!
//! # `IgnoreHexproof`
//!
//! Hexproof on the permanents the expression names.
//!
//! Hexproof ([CR 702.11b]) on the permanents the expression names, as it stops the spells and
//! abilities the maker's controller controls. With [`crate::When::AsUsual`], for "you",
//! "Creatures your opponents control can be the targets of spells and abilities as though they
//! didn't have hexproof.", as Nowhere to Run says. It covers each "hexproof from [quality]",
//! which "is a hexproof ability" ([CR 702.11d]), and does nothing about shroud or protection.
//! The permanents keep the keyword, and it still stops any other player.
//!
//! [CR 702.11b]: https://yawgatog.com/resources/magic-rules/#R70211b
//! [CR 702.11d]: https://yawgatog.com/resources/magic-rules/#R70211d
//!
//! # `IgnoreShroud`
//!
//! These can be the target of spells and abilities these players control as though they didn't have
//! shroud.
//!
//! Shroud ([CR 702.18a]) on the permanents the expression names, as it stops the spells and
//! abilities these players control: "Until end of turn, Autumn Willow can be the target of spells
//! and abilities controlled by target player as though it didn't have shroud." Made with
//! [`crate::When::AsUsual`], by a resolved effect alone, about the permanent with the ability. The
//! player is settled as the effect begins ([`crate::Players::Target`]) and may be you, and effects for
//! different players add up. It follows the object, so one that leaves and returns has shroud
//! against everybody. It does nothing about hexproof or protection. A target is checked again as the
//! spell or ability resolves, for the player who controls it then ([CR 608.2b]).
//!
//! [CR 702.18a]: https://yawgatog.com/resources/magic-rules/#R70218a
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//!
//! # `BecomeEnchanted`
//!
//! These can't be enchanted. Auras already attached stay.
//!
//! "Noncreature artifacts you control can't be enchanted. This effect doesn't remove Auras already
//! attached to those artifacts." ([CR 303.4]): with [`crate::When::Never`], for "you". An Aura spell
//! can't target such a permanent, and one that does already has an illegal target as it resolves. No
//! Aura enters the battlefield attached to it, and none is moved onto it. An Aura that is attached
//! stays. The filter is read for the controller of the permanent that says it, at the time an Aura
//! would be attached. Guardian Beast says it.
//!
//! [CR 303.4]: https://yawgatog.com/resources/magic-rules/#R3034
//!
//! # `GainControl`
//!
//! These players can't gain control of these.
//!
//! "Other players can't gain control of them." ([CR 101.2]): with [`crate::When::Never`], for
//! [`crate::Players::EachOpponent`]. An effect that would give such a player control of one of these
//! permanents does nothing to it, even if the ban ends later, and an exchange that has one of them
//! change hands so does nothing at all ([CR 701.12a]). Which permanents an instruction can't give is
//! settled before it gives any. A change of control that applies already stays. Guardian Beast says it.
//!
//! [CR 701.12a]: https://yawgatog.com/resources/magic-rules/#R70112a
//!
//! # `TriggerWard`
//!
//! The triggering of the ward abilities of the permanents.
//!
//! The triggering of the ward abilities ([CR 702.21a]) of the permanents the expression names:
//! "Ward is a triggered ability." With [`crate::When::Never`], for "you", "Ward abilities of
//! those creatures don't trigger.", whoever controls the spell or ability that targets one.
//! Nowhere to Run says it.
//!
//! [CR 702.21a]: https://yawgatog.com/resources/magic-rules/#R70221a
//!
//! # `CantSearchLibraryByOpponents`
//!
//! Spells and abilities opponents control can't cause their controller to search their library ().
//!
//! "Spells and abilities your opponents control can't cause their controller to search their
//! library." ([CR 701.23], [CR 101.2]). Made with [`crate::When::Never`] for
//! [`crate::Players::EachOpponent`]. When a resolving spell or ability's controller is affected
//! and would search their own library, the search is skipped and does not trigger "whenever a
//! player searches their library" abilities; subsequent non-search instructions such as shuffling
//! still resolve. Ashiok, Dream Render says it.
//!
//! # `SearchLibraries`
//!
//! "Players can't search libraries." ([CR 701.23], [CR 101.2]). Made with
//! [`crate::When::Never`], and the players are those who can't search, whoever controls the spell
//! or ability that tells them to and whoever owns the library. A search that is stopped finds
//! nothing, shows no card and is no search for the abilities that trigger on one. The instructions
//! after it, such as shuffling, still happen. Asked of the permanents that say it, so that a player
//! can ignore one of them ([`Governed::Ignored`]) and not another. Leonin Arbiter. A resolving effect
//! says it for a while, as Shadow of Doubt's "Players can't search libraries this turn.", which
//! nobody ignores.
//!
//! # `Ignored`
//!
//! The permanent whose effect a player ignores ().
//!
//! The effect of a permanent's static ability that one player ignores ([CR 116.2d]): "Some effects
//! from static abilities allow a player to take an action to ignore the effect from that ability
//! for a duration." Only [`crate::KeywordEffect::IgnoreThis`] starts it, as [`super::IGNORED`], on
//! the permanent whose effect is ignored, with the seat of the player who ignores it, so it names
//! no objects. The rules that read a ban which players may ignore ask for it.
//!
//! # `EndedFor`
//!
//! The effect on a permanent that a player may pay this to end ().
//!
//! The mark that one player may pay the cost to end an effect on the permanent it is on ("You may
//! pay {W} to end this effect.", see CR 116.2c). Only [`crate::KeywordEffect::MayPayToEnd`] starts
//! it, made with [`crate::RuleChange::ended_for`], with the seat of the player who may pay. The
//! special action it allows is in the rules' `game::end_effect` module.
//!
//! # `CantCauseDiscardOrSacrifice`
//!
//! Spells and abilities opponents control can't cause you to discard or sacrifice ().
//!
//! "Spells and abilities your opponents control can't cause you to discard cards or sacrifice
//! permanents." ([CR 701.9], [CR 701.21], [CR 101.2]). Made with [`crate::When::Never`] for
//! [`crate::Players::You`]. Blocks both mandatory and optional discards and sacrifices caused by
//! resolving spells and abilities an opponent controls, without blocking costs, the player's own
//! spells or abilities, cleanup discards, or state-based actions. Tamiyo, Collector of Tales says
//! it.
//!
//! # `CantCauseSacrifice`
//!
//! Spells and abilities opponents control can't cause you to sacrifice permanents ().
//!
//! "Spells and abilities your opponents control can't cause you to sacrifice permanents."
//! ([CR 701.21], [CR 101.2]): as [`super::Governed::CantCauseDiscardOrSacrifice`], but discards are
//! not stopped. Sigarda, Host of Herons.
//!
//! # `TargetGraveyardCards`
//!
//! Choosing a card in a graveyard as a target.
//!
//! "Cards in graveyards can't be the targets of spells or abilities." ([CR 115.1]): "The targets
//! are object(s) and/or player(s) the spell or ability will affect." Made with
//! [`crate::When::Never`], and the players are those whose spells and abilities it stops. What
//! affects a card in a graveyard without targeting it is not stopped. Dennick, Pious Apprentice.
//!
//! # `TargetWithSpellsOrActivated`
//!
//! "Players and permanents can't be the targets of spells or activated abilities." ([CR 115.1]).
//! Made with [`crate::When::Never`], and the players are those whose spells and activated abilities
//! it stops: [`crate::Players::EachPlayer`] here. It covers every player and permanent, those that
//! arrive later among them ([CR 611.2c]), and an Aura spell, which targets what it would enchant
//! ([CR 115.1b]). A spell or activated ability that has such a target already finds it illegal as it
//! resolves ([CR 608.2b]). Triggered abilities can still target anything, and spells on the stack
//! and cards in graveyards can still be targeted. Peace Talks.
//!
//! # `CantTargetWhenCasting`
//!
//! What this spell can't target as it is cast.
//!
//! "You can't choose [a permanent the filter accepts] as this spell's target as you cast it." It
//! limits only what the spell may target as it is cast ([CR 601.2c]), so a target that comes to
//! match later stays legal, and so does one that an effect gives the spell. It is read off the face
//! being cast, never a rule in force: made with [`crate::RuleChange::cant_target_when_casting`] on a
//! static ability that works on the stack.
//!
//! # `CantBeTargetedByOpponents`
//!
//! Matching objects on the battlefield or in graveyards can't be targeted by opponents' spells or
//! abilities ().
//!
//! "Lands on the battlefield and land cards in graveyards can't be the targets of spells or
//! abilities your opponents control." ([CR 115.1], [CR 101.2]). Made with [`crate::When::Never`]
//! for [`crate::Players::You`]. Applies to matching battlefield permanents and graveyard cards,
//! and is not hexproof so effects that ignore hexproof do not bypass it. A resolved effect may say
//! it of a target, or of the battlefield permanents a filter accepts, those that arrive later among
//! them ("creatures you control ... this turn", Veilstone Amulet). Tomik, Distinguished
//! Advokist says it. Canopy Cover says it of the creature it enchants
//! ([`crate::Objects::AttachedTo`]), and "your opponents" are those of the player who controls the
//! Aura, one of whom may control the creature.
//!
//! # `CantBeTargetedByOpponentsSpells`
//!
//! Objects can't be the targets of matching spells your opponents control ().
//!
//! "[This creature] can't be the target of black or red spells your opponents control."
//! ([CR 115.1a], [CR 115.1b], [CR 101.2]). Made with [`crate::When::Never`] for
//! [`crate::Players::You`]. The objects are the permanent with the ability
//! ([`crate::Objects::This`]) or those `CantBeTargetedByOpponents` takes. It stops each spell those
//! players control that `spells` accepts, an Aura spell and a copy of a spell included, as its
//! targets are chosen, changed ([CR 115.7a]) and checked again as it resolves ([CR 608.2b]). The
//! filter asks only for the spell's colors, card types and subtypes
//! ([`crate::Filter::accepts_qualities`]), which a spell has before it is on the stack too, so a spell that is both black and green is a
//! black spell. Abilities are not stopped, whatever the color of their source. It is not hexproof,
//! so effects that ignore hexproof do not bypass it. Fiendslayer Paladin says it.
//!
//! A resolving spell or ability may start it for a duration too, of permanents on the battlefield
//! that a filter accepts, read for the player who controlled the spell: "Permanents you control
//! can't be the targets of blue or black spells your opponents control this turn." It covers those
//! that player comes to control later in the turn, and none that they lose ([CR 611.2c]). Display of
//! Dominance says it.
//!
//! # `CantBeTargetedByOpponentsAbilities`
//!
//! The same of abilities from matching sources your opponents control ().
//!
//! "This creature can't be the target of abilities from artifact sources your opponents control."
//! ([CR 115.1c], [CR 115.1d], [CR 101.2]). Made with [`crate::When::Never`] for
//! [`crate::Players::You`] by a static ability. The objects are the permanent with the ability
//! ([`crate::Objects::This`]) or those `CantBeTargetedByOpponents` takes from a filter. It stops
//! each activated and triggered ability whose source `sources` accepts and an opponent of the
//! rule's controller controls, as its targets are chosen, changed ([CR 115.7a]) and checked again
//! as it resolves ([CR 608.2b]). The source's controller is asked then, who may no longer be the
//! ability's. The filter asks only for the source's colors, card types and subtypes
//! ([`crate::Filter::accepts_qualities`]), and a source that has left the zone it was in is read as
//! it last existed there. Spells, artifact spells included, may still target the objects. It is
//! not hexproof, so effects that ignore hexproof do not bypass it. Species 8472 says it.
//!
//! # `TargetedBySource`
//!
//! A source matching the filter cannot target these objects ().
//!
//! "This creature can't be the target of nongreen spells or abilities from nongreen sources."
//! ([CR 115.1], [CR 101.2]). Made with [`crate::When::Never`] for [`crate::Players::EachPlayer`],
//! because it stops the spells and abilities of every player, the controller of the objects
//! included. The objects are those `CantBeTargetedByOpponentsSpells` takes. The filter is asked of a
//! spell itself and of the source of an ability, and asks only for colors, card types and subtypes
//! ([`crate::Filter::accepts_qualities`]). So a colorless Equipment is a nongreen source, and a red
//! and green spell is not nongreen. Targets are checked as they are chosen ([CR 601.2c]), changed
//! ([CR 115.7a]) and checked again on resolution ([CR 608.2b]), where the source of an ability that
//! has left the zone it was in is read as it last existed there. It is neither protection nor
//! hexproof: a nongreen source may still damage or block the object, or affect it without targeting
//! it, and effects that ignore hexproof do not bypass it. Gaea's Revenge says it.
//!
//! # `CantTargetWithAbilities`
//!
//! The affected players can't target these objects with abilities they control ().
//!
//! "[This creature] can't be the target of abilities your opponents control." ([CR 115.1c],
//! [CR 115.1d], [CR 101.2]). Made with [`crate::When::Never`] by a static ability, for the players
//! whose abilities it stops: [`crate::Players::EachOpponent`] here. The objects are the permanent
//! with the ability ([`crate::Objects::This`]) or permanents that a filter accepts. It stops each
//! activated and triggered ability those players control, a copy of one included, as its targets
//! are chosen, changed ([CR 115.7a]) and checked again as it resolves ([CR 608.2b]). Spells, Aura
//! spells and copies of spells included, may still target the objects, and so may the abilities of
//! any other player. What an ability affects without targeting it is not stopped. It is not
//! hexproof, so effects that ignore hexproof do not bypass it. Shanna, Sisay's Legacy says it.
//!
//! # `MustTarget`
//!
//! The affected players must choose at least one of these objects as a target if able ().
//!
//! "While an opponent is choosing targets as part of casting a spell they control or activating an
//! ability they control, that player must choose at least one Flagbearer on the battlefield if
//! able." ([CR 601.2c]). Made with [`crate::When::AsUsual`] by a static ability, for the players who
//! must: [`crate::Players::EachOpponent`] here. The objects are permanents that a filter accepts,
//! whoever controls them, read for the controller of the permanent with the ability. It is a
//! requirement on the whole announcement: one such target among all of them is enough, however many
//! permanents require one, and a target is left free while a later one can still be such an object.
//! "Up to" a number of targets then includes one. The player need not choose what they can't target
//! or what would leave a required target without a choice. Modes are chosen before targets, so it
//! does not limit them. Triggered abilities, changes of targets and new targets for a copy are not
//! covered, and neither is a target that is chosen at random or by another player. Standard Bearer
//! and Coalition Honor Guard say it.
//!
//! # `IgnoreOpponentHexproof`
//!
//! Opponents and their permanents with hexproof can be targeted by your spells and abilities as
//! though they didn't have hexproof ().
//!
//! "Your opponents and permanents your opponents control with hexproof can be the targets of
//! spells and abilities you control as though they didn't have hexproof." ([CR 702.11]). Made
//! with [`crate::When::AsUsual`] for [`crate::Players::You`]. Covers opponent players with
//! hexproof (including hexproof from a color) and hexproof permanents they control, without
//! bypassing shroud or protection. Kaya, Bane of the Dead says it.
//!
//! # `IgnoreOpponentHexproofFor`
//!
//! Ignore opponents' hexproof and that of matching permanents they control when this rule's
//! controller chooses targets ().
//!
//! "Until end of turn, your opponents and creatures your opponents control with hexproof can be
//! the targets of spells and abilities you control as though they didn't have hexproof."
//! ([CR 702.11]). Made with [`crate::When::AsUsual`] for [`crate::Players::You`] by a spell or
//! ability that resolves. Covers what `IgnoreOpponentHexproof` does for opponents, but only the
//! permanents that the filter accepts as targets are chosen and again as the spell or ability
//! resolves, so a land that stops being a creature is protected again. Detection Tower says it.
//!
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 116.2d]: https://yawgatog.com/resources/magic-rules/#R1162d
//! [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
//! [CR 115.1a]: https://yawgatog.com/resources/magic-rules/#R1151a
//! [CR 115.1b]: https://yawgatog.com/resources/magic-rules/#R1151b
//! [CR 115.1c]: https://yawgatog.com/resources/magic-rules/#R1151c
//! [CR 115.1d]: https://yawgatog.com/resources/magic-rules/#R1151d
//! [CR 115.7a]: https://yawgatog.com/resources/magic-rules/#R1157a
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//! [CR 701.9]: https://yawgatog.com/resources/magic-rules/#R7019
//! [CR 701.21]: https://yawgatog.com/resources/magic-rules/#R70121
//! [CR 701.23]: https://yawgatog.com/resources/magic-rules/#R70123
//! [CR 702.11]: https://yawgatog.com/resources/magic-rules/#R70211
//!
//! # `CounterBy`
//!
//! Spells matching `by` can't counter these objects ().
//!
//! "Spells you control can't be countered by blue or black spells this turn." As
//! [`Governed::Counter`] of [`Objects::All`] on the stack, but only a spell that `by` accepts
//! can't counter them ([CR 701.6a]): "To counter a spell or ability means to cancel it,
//! removing it from the stack." An ability, or a spell `by` rejects, still counters. The filter
//! is read of the countering spell's own characteristics. Made with [`When::Never`].
//! Autumn's Veil.
//!
//! [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
//!
//! # `CantBeTargetedBySpells`
//!
//! Objects can't be the targets of matching spells, whoever controls them, as "creatures you
//! control can't be the targets of blue or black spells this turn" says of Autumn's Veil (see
//! CR 115.4). Abilities still target them. Made with [`When::Never`].
//!
//! "[This creature] can't be the target of Aura spells" names a subtype: the spell's own, as it is on
//! the stack, so a card cast with bestow is an Aura spell (see CR 702.103b). An Aura that is moved, or
//! put onto the battlefield without being cast, targets nothing and can be attached. Bartel Runeaxe.
//!
//! # `CantBeTargetedByAbilities`
//!
//! These can't be the target of abilities from matching sources.
//!
//! "Enchanted creature can't be the target of abilities from artifact sources." ([CR 115.1c], [CR
//! 115.1d], [CR 101.2]). As `CantBeTargetedByOpponentsAbilities`, but it stops the abilities of every
//! player, the controller's own included. The objects may also be what the permanent with the
//! ability is attached to ([`crate::Objects::AttachedTo`]). Spells from artifact cards may still
//! target them. Made with [`When::Never`] for [`crate::Players::You`] by a static ability. Artifact
//! Ward.
//!
//! # `CantBeTargetedByOnly`
//!
//! Objects can't be the targets of spells or abilities that can target only what the filter accepts
//! ().
//!
//! "This creature can't be the target of spells that can target only Walls or of abilities that can
//! target only Walls.": a spell or ability can't target these objects if each of its targets, in
//! every mode it has, can be only a permanent that the filter accepts (see CR 115.1). That is a
//! question about its text and not about what is on the battlefield, so "target creature" can target
//! them even while every creature is a Wall. It holds for the controller's own spells too, and is
//! read again as the spell or ability resolves (see CR 608.2b). Made with [`When::Never`] by a
//! static ability. Wall of Shadows.
//!
//! # `PlayerProtection`
//!
//! "You have protection from [quality]" ([CR 702.16a]), for a quality [`PlayerRules`] lacks.
//!
//! [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a

#[cfg(doc)]
use super::Governed;
#[cfg(doc)]
use super::When;
#[cfg(doc)]
use crate::continuous::PlayerRules;
