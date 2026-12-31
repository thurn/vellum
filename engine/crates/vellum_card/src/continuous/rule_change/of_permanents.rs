//! The rules that [`super::Governed::OfPermanents`] changes about some permanents.

use crate::counter::CounterKind;
use crate::filter::Filter;

/// A change to a rule about the permanents that [`super::Governed::OfPermanents`] names, for the
/// player who controls the ability that makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermanentRule {
    /// "You may activate abilities of creatures you control as though those creatures had haste.":
    /// the player may pay {T} and {Q} of these creatures ([CR 302.6]): "A creature's activated
    /// ability with the tap symbol or the untap symbol in its activation cost can't be activated
    /// unless the creature has been under its controller's control continuously since their most
    /// recent turn began." The creatures don't have haste, so they can't attack any sooner. Only a
    /// static ability says it, of the creatures a filter accepts. Tyvar, Jubilant Brawler.
    ///
    /// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
    ActivateAsThoughHasty,
    /// "No more than one creature can attack [this permanent] each combat.": a restriction on the
    /// declaration of attackers ([CR 508.1c]): "The active player checks each creature they control
    /// to see whether it's affected by any restrictions (effects that say a creature can't attack,
    /// or that it can't attack unless some condition is met)." A creature put onto the battlefield
    /// attacking may still attack it (see CR 508.4c). Only a static ability of the planeswalker
    /// says it, of itself. The Eternal Wanderer.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    AttackedByAtMost(u8),
    /// "You may activate loyalty abilities of [this permanent] twice this turn rather than only
    /// once." ([CR 606.3]): "but only if no player has previously activated a loyalty ability of
    /// that permanent that turn." Several of them still allow two. A resolving effect starts it for
    /// the turn (Kaito, Dancing Shadow), or a static ability of the permanent says it of itself,
    /// "twice each turn" (Urza, Planeswalker). Either may say it of the "planeswalkers you
    /// control" that a filter accepts, which are read as an ability would be activated, so one
    /// that enters after an effect began is among them (Urza Assembles the Titans).
    ///
    /// [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
    ActivateLoyaltyTwice,
    /// "[Permanents] can't have [kind] counters put on them." ([CR 122.1], [CR 122.6]): applies
    /// both to counters put on the permanent while on the battlefield and to counters it would be
    /// given as it enters the battlefield. Only a static ability says it, of the permanents a
    /// filter accepts. Blightbeetle.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    CantGetCounters(CounterKind),
    /// "[It] can't have counters put on it for as long as [this permanent] remains on the
    /// battlefield.": forbid placement of any counter while this rule applies ([CR 122.1],
    /// [CR 122.6]). A resolving effect says it of each permanent it targeted or acted on, so
    /// the permanent keeps the rule under a new controller, and a card that leaves and returns is
    /// a new object without it (see CR 400.7). Suncleanser. Or a static ability says it of the
    /// permanents a filter accepts, as [`PermanentRule::CantGetCounters`] is said of one kind:
    /// "Counters can't be put on artifacts, creatures, enchantments, or lands." Solemnity. Or a
    /// static ability says it of its own permanent, which then enters without counters too: "This
    /// creature can't have counters put on it." Melira's Keepers.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    CantGetAnyCounters,
    /// "Rasputin can't have more than seven dream counters on it.": all but that many counters of the
    /// kind are removed from the permanent as a state-based action ([CR 704.5r]), and counters put
    /// on it stop at the limit. Only a static ability says it, of its own permanent
    /// ([`crate::RuleChange::counters_at_most`]). Rasputin Dreamweaver.
    ///
    /// [CR 704.5r]: https://yawgatog.com/resources/magic-rules/#R7045r
    CountersAtMost(CounterKind, u8),
    /// "Lethal damage dealt to creatures you control is determined by their power rather than their
    /// toughness.": wherever the rules compare damage with a creature's toughness, they compare it
    /// with its power: as state-based actions destroy it ([CR 704.5g]), as trample assigns lethal
    /// damage, and for excess damage. Zilortha's rulings: "A creature with 0 power isn't destroyed
    /// unless it has at least 1 damage marked on it.", and a creature with toughness 0 still goes to
    /// the graveyard. Only a static ability says it, of the creatures a filter accepts.
    ///
    /// [CR 704.5g]: https://yawgatog.com/resources/magic-rules/#R7045g
    LethalDamageByPower,
    /// "This can't be destroyed by lethal damage unless lethal damage dealt by a single source is
    /// marked on it.": state-based actions destroy the creature for the damage marked on it
    /// ([CR 704.5g]) only once one object dealt as much of that as is lethal, in one event or in
    /// several. Damage from a source that has left still counts, and one that left and came back is
    /// another source (see CR 400.7). A source with deathtouch destroys the creature all the same
    /// (see CR 704.5h), as do toughness 0 and effects that destroy it. What a player must assign to
    /// it as lethal combat damage stays the same (see CR 510.1c). Only a static ability of the creature
    /// says it, of itself. Ogre Enforcer.
    ///
    /// [CR 704.5g]: https://yawgatog.com/resources/magic-rules/#R7045g
    LethalDamageFromOneSource,
    /// "Planeswalkers you control aren't put into their owners' graveyards for having 0 loyalty.":
    /// the state-based action of [CR 704.5i] passes over them: "If a planeswalker has loyalty 0,
    /// it's put into its owner's graveyard." One that is also a creature still goes there for its
    /// toughness or its damage. Its abilities that cost [0] or add counters may still be activated.
    /// Only a static ability says it, of the planeswalkers a filter accepts. Sanctum Lurker.
    ///
    /// [CR 704.5i]: https://yawgatog.com/resources/magic-rules/#R7045i
    SurvivesZeroLoyalty,
    /// "Creatures you control can boast twice during each of your turns rather than once.": each
    /// boast ability of these creatures may be activated twice in a turn of the player who controls
    /// the ability that says this, where boast allows once ([CR 702.142a]): "Activate only if this
    /// creature attacked this turn and only once each turn." The creature must still have attacked.
    /// In another player's turn one activation is all there is, and several of these still allow
    /// two. Only a static ability says it, of the creatures a filter accepts. Birgi, God of
    /// Storytelling.
    ///
    /// [CR 702.142a]: https://yawgatog.com/resources/magic-rules/#R702142a
    BoastTwice,
    /// "This Equipment can be attached only to [a creature the filter accepts].": an attachment to
    /// anything else is illegal, so an effect that would make one does nothing ([CR 701.3b]), and
    /// one that becomes illegal is undone by a state-based action ([CR 704.5n]): "If an Equipment
    /// or Fortification is attached to an illegal permanent or to a player, it becomes unattached
    /// from that permanent or player." It limits no target, so equip may still target any creature
    /// its player controls. The filter is read for the Equipment's controller. Only a static
    /// ability of the Equipment says it, of itself. Gate Smasher.
    ///
    /// [CR 701.3b]: https://yawgatog.com/resources/magic-rules/#R7013b
    /// [CR 704.5n]: https://yawgatog.com/resources/magic-rules/#R7045n
    AttachedOnlyTo(&'static Filter),
    /// "This creature can't be equipped.": no Equipment can be attached to it ([CR 301.5]), so an
    /// effect that would attach one does nothing ([CR 701.3b]), and one that is attached as the
    /// creature gains this becomes unattached ([CR 704.5n]). It limits no target, so equip may
    /// still target it, as Goblin Brawler's ruling says: "the Equipment will fail to move onto
    /// it." Only a static ability of the creature says it, of itself. Goblin Brawler.
    ///
    /// [CR 301.5]: https://yawgatog.com/resources/magic-rules/#R3015
    /// [CR 701.3b]: https://yawgatog.com/resources/magic-rules/#R7013b
    /// [CR 704.5n]: https://yawgatog.com/resources/magic-rules/#R7045n
    CantBeEquipped,
    /// "This token can't be enchanted.": no Aura can be attached to it ([CR 303.4]), so one put onto
    /// the battlefield can't choose it (see CR 303.4f), and one that is attached as the permanent
    /// gains this is put into its owner's graveyard ([CR 704.5m]). It limits no target, since only
    /// the enchant ability restricts "what an Aura spell can target" ([CR 702.5a]): such a spell may
    /// still target it, and the Aura doesn't stay. Only a static ability of the permanent says it,
    /// of itself. "Noncreature artifacts you control can't be enchanted", which leaves the Auras
    /// already attached, is [`super::Governed::BecomeEnchanted`]. Tetravus.
    ///
    /// [CR 303.4]: https://yawgatog.com/resources/magic-rules/#R3034
    /// [CR 702.5a]: https://yawgatog.com/resources/magic-rules/#R7025a
    /// [CR 704.5m]: https://yawgatog.com/resources/magic-rules/#R7045m
    CantBeEnchanted,
    /// "[Enchanted permanent] can't be enchanted by other Auras.": no Aura but the one that says
    /// this can enchant it ([CR 303.4]): "Other effects can limit what a permanent can be enchanted
    /// by." An Aura that is attached to it is put into its owner's graveyard ([CR 704.5m]), and one
    /// put onto the battlefield can't choose it (see CR 303.4f). Two permanents that say it of one
    /// permanent remove each other. It limits no target, since an Aura spell's target "is defined by its enchant
    /// ability" ([CR 303.4a]): such a spell may still target it, and the Aura doesn't stay. Only a
    /// static ability of an Aura says it, of what it enchants. Consecrate Land.
    ///
    /// [CR 303.4]: https://yawgatog.com/resources/magic-rules/#R3034
    /// [CR 303.4a]: https://yawgatog.com/resources/magic-rules/#R3034a
    /// [CR 704.5m]: https://yawgatog.com/resources/magic-rules/#R7045m
    CantBeEnchantedByOthers,
    /// "[Enchanted permanent] can't be beamed up." ([CR 702.196b]): "If a creature can't be beamed
    /// up, its controller can't return it to its owner's hand to pay the portion of a beam me up
    /// cost that requires them to return a creature they control to its owner's hand." It may still
    /// be returned for any other cost or by an effect. Only a static ability says it, of its own
    /// permanent or of the one it is attached to. Marooned.
    ///
    /// [CR 702.196b]: https://yawgatog.com/resources/magic-rules/#R702196b
    CantBeBeamedUp,
}

impl PermanentRule {
    /// Whether it keeps counters of `kind` from being put on its permanents.
    pub fn stops_counters(self, kind: CounterKind) -> bool {
        match self {
            PermanentRule::CantGetCounters(of) => of == kind,
            PermanentRule::CantGetAnyCounters => true,
            PermanentRule::ActivateAsThoughHasty
            | PermanentRule::CountersAtMost(..)
            | PermanentRule::AttackedByAtMost(_)
            | PermanentRule::ActivateLoyaltyTwice
            | PermanentRule::LethalDamageByPower
            | PermanentRule::LethalDamageFromOneSource
            | PermanentRule::SurvivesZeroLoyalty
            | PermanentRule::BoastTwice
            | PermanentRule::AttachedOnlyTo(_)
            | PermanentRule::CantBeEquipped
            | PermanentRule::CantBeEnchanted
            | PermanentRule::CantBeEnchantedByOthers
            | PermanentRule::CantBeBeamedUp => false,
        }
    }

    /// What a player it is for is like, for a card's prompt and for an unchecked rule's message:
    /// "with loyalty abilities they may activate twice each turn".
    pub(super) fn words(self) -> String {
        match self {
            PermanentRule::ActivateAsThoughHasty => {
                "activating abilities of creatures as though they had haste".to_owned()
            }
            PermanentRule::AttackedByAtMost(limit) => {
                format!("with planeswalkers that at most {limit} creatures can attack each combat")
            }
            PermanentRule::ActivateLoyaltyTwice => {
                "with loyalty abilities they may activate twice each turn".to_owned()
            }
            PermanentRule::CantGetCounters(kind) => format!(
                "with permanents that can't have {} counters put on them",
                kind.name()
            ),
            PermanentRule::CountersAtMost(kind, limit) => format!(
                "with permanents that can't have more than {limit} {} counters on them",
                kind.name()
            ),
            PermanentRule::CantGetAnyCounters => {
                "with permanents that can't have counters put on them".to_owned()
            }
            PermanentRule::LethalDamageByPower => {
                "with creatures whose power says what damage is lethal".to_owned()
            }
            PermanentRule::LethalDamageFromOneSource => {
                "with creatures that only the damage of a single source destroys".to_owned()
            }
            PermanentRule::SurvivesZeroLoyalty => {
                "with planeswalkers that stay with 0 loyalty".to_owned()
            }
            PermanentRule::BoastTwice => {
                "with creatures that can boast twice during each of their turns".to_owned()
            }
            PermanentRule::AttachedOnlyTo(_) => {
                "with Equipment that can be attached only to some creatures".to_owned()
            }
            PermanentRule::CantBeEquipped => "with creatures that can't be equipped".to_owned(),
            PermanentRule::CantBeEnchanted => "with permanents that can't be enchanted".to_owned(),
            PermanentRule::CantBeEnchantedByOthers => {
                "with permanents that can't be enchanted by other Auras".to_owned()
            }
            PermanentRule::CantBeBeamedUp => "with permanents that can't be beamed up".to_owned(),
        }
    }
}
