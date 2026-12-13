//! `Filter`: the predicates targets and affected sets are written in.

use crate::characteristics::{Colors, Keywords, Subtype, Supertypes, Types};
use crate::counter::CounterKind;
use crate::effect::Players;
use crate::ids::Zone;
use crate::words::{ColorWords, SubtypeWord};

/// A predicate over objects. Evaluating one is a pass over a candidate set; the hot ones
/// become ANDs over per-slot attribute bitboards as the cards that need them arrive.
///
/// A permanent's characteristics and controller are its derived ones, after continuous
/// effects; elsewhere they are the face's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Filter {
    Any,
    /// Has at least one of these card types.
    Types(Types),
    Supertypes(Supertypes),
    /// Has all of these keyword abilities.
    Keywords(Keywords),
    /// Has this subtype: "Aura", "a Mountain". The word is read through the text changes of
    /// the object the filter is printed on ([`crate::words`]); [`Filter::Subtype`] builds it.
    SubtypeWord(SubtypeWord),
    /// Is at least one of these colors: "a blue card". The words are read as
    /// [`Filter::SubtypeWord`]'s is; [`Filter::Colors`] builds it.
    ColorWords(ColorWords),
    /// Has no color ([CR 105.2c]): "A colorless object has no color." Read of the object's
    /// colors after characteristic-defining abilities and effects, so a card with devoid is
    /// colorless and a colorless card an effect made blue is not: "colorless Eldrazi spells".
    ///
    /// [CR 105.2c]: https://yawgatog.com/resources/magic-rules/#R1052c
    Colorless,
    /// Has one or more colors ([CR 105.2]): "An object can be one or more of the five colors,
    /// or it can be no color at all." Read as [`Filter::Colorless`] is: "colored spell".
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    Colored,
    /// Controlled by (on the battlefield or stack) or owned by (elsewhere) one of these
    /// players, read for the controller of the spell or ability the filter is part of: "you
    /// control", "an opponent controls", "your graveyard"
    /// ([CR 109.4](https://yawgatog.com/resources/magic-rules/#R1094)): "Only objects on the
    /// stack or on the battlefield have a controller." Held by reference, as a [`Players`]
    /// names objects and so filters.
    ///
    /// The players are the card's words, not what they come to in a two-player game.
    /// "You don't control" is `Filter::Not(&Filter::Whose(&Players::You))`, which a
    /// teammate's object passes and [`Players::EachOpponent`] does not
    /// ([CR 102.3](https://yawgatog.com/resources/magic-rules/#R1023)): "a player's
    /// teammates are the other players on their team, and the player's opponents are all
    /// players not on their team."
    Whose(&'static Players),
    /// Owned by one of these players, wherever it is, read as [`Filter::Whose`] is: "creature
    /// you own" ([CR 108.3]): "The owner of a card in the game is the player who started the
    /// game with it in their deck."
    ///
    /// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
    Owned(&'static Players),
    Tapped,
    /// Was declared as an attacker this turn ([CR 508.4]).
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    AttackedThisTurn,
    /// Has one or more counters of this kind: "creatures you control with +1/+1 counters on
    /// them", "a creature with a +1/+1 counter on it".
    WithCounter(CounterKind),
    /// Is a token ([CR 111.1](https://yawgatog.com/resources/magic-rules/#R1111)): "Some
    /// effects put tokens onto the battlefield." Not a token is "nontoken".
    Token,
    /// Is a commander ([CR 903.3]): "This designation is not a characteristic of the object
    /// represented by the card; rather, it is an attribute of the card itself." A copy of a
    /// commander is not one. Not a commander is "noncommander".
    ///
    /// What it names depends on the zone it is read in ([CR 903.3d]): "If an effect refers to
    /// controlling a commander, it refers to a permanent on the battlefield that is a
    /// commander. If an effect refers to casting a commander, it refers to a spell that is a
    /// commander. If an effect refers to a commander in a specific zone, it refers to a card in
    /// that zone that is a commander." So Bastion Protector's "commander creatures you control"
    /// is this with [`Filter::Whose`] over the battlefield, and Command Beacon's "your commander
    /// ... from the command zone" is this with [`Filter::Owned`] over that zone
    /// ([`crate::your_commander_in_command_zone`]). In a game without commanders it passes
    /// nothing.
    ///
    /// [CR 903.3]: https://yawgatog.com/resources/magic-rules/#R9033
    /// [CR 903.3d]: https://yawgatog.com/resources/magic-rules/#R9033d
    Commander,
    /// Has this name: "creatures named Wolves of the Hunt"
    /// ([CR 201.2a](https://yawgatog.com/resources/magic-rules/#R2012a)): "Two or more objects
    /// have the same name if they have at least one name in common". A name is a copiable
    /// value ([CR 707.2](https://yawgatog.com/resources/magic-rules/#R7072)), so a copy of a
    /// permanent with the name has it too. A face-down permanent has no name and never passes.
    Named(&'static str),
    /// Has a name in common with one of these objects, as Surgical Extraction's "cards with the
    /// same name as that card" and Maelstrom Pulse's "all other permanents with the same name
    /// as that permanent" ([CR 201.2a]): "Two or more objects have the same name if they have
    /// at least one name in common, even if one or more of those objects have additional names."
    /// Names are copiable values, which no text-changing effect touches, and a split card off
    /// the stack has both its names. An object with no name, such as a face-down permanent,
    /// shares none. Only a resolution names the objects, so only the interpreter reads it
    /// ([`Filter::compares_names`]).
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    SameNameAs(&'static crate::Objects),
    /// Has the card name an [`crate::Effect::ChooseValue`] earlier in the same resolution
    /// chose, as Cabal Therapy's "discards all cards with that name" and Slaughter Games'
    /// "any number of cards with that name" ([CR 201.2a]): "Two or more objects have the same
    /// name if they have at least one name in common". A name is a copiable value, so a
    /// split card has both of its halves' names. With no name chosen, or "another card"
    /// chosen, no object passes. Only a resolution chooses the name, so only the interpreter
    /// reads it ([`Filter::compares_names`]).
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    HasChosenName,
    ManaValueAtMost(u8),
    /// Power N or less: "creature an opponent controls with power 3 or less". A permanent's
    /// power is its derived one, after continuous effects
    /// ([CR 613.4](https://yawgatog.com/resources/magic-rules/#R6134)); elsewhere it is the
    /// face's.
    PowerAtMost(i8),
    /// Mana value X or less, X being the value of the spell or ability whose target this is
    /// (Thieving Skydiver's "target artifact with mana value X or less").
    ManaValueAtMostX,
    /// Mana value less than or equal to the power of the object the filter is printed on,
    /// as Arcane Proxy's "instant or sorcery card with mana value less than or equal to this
    /// creature's power". The power is read whenever the filter is, so a target that the
    /// creature's power has fallen below is illegal as the ability resolves (see
    /// [CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)); once the creature has
    /// left the battlefield, its last known power is used
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)). Only a target's
    /// filter says it, and a filter has this or [`Filter::ManaValueAtMostX`], never both: the
    /// target rules read the power where they would read X.
    ManaValueAtMostPower,
    /// Mana value equal to an amount read for the object the filter is printed on, as the
    /// spell of Chalice of the Void's "Whenever a player casts a spell with mana value equal to
    /// the number of charge counters on this artifact" or the target of Sanctum Prelate's
    /// chosen number. A spell's mana value counts its X ([CR 202.3e]).
    ///
    /// Only a cast trigger's spell says it ([`crate::Trigger::casts`]), where it is read once,
    /// as the spell is cast: a counter added to Chalice of the Void after the trigger changes
    /// nothing. The trigger's reader evaluates the amount for the ability's source and passes
    /// it where it would pass X, as for [`Filter::ManaValueAtMostPower`].
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    ManaValueIs(&'static crate::Amount),
    /// Mana value greater than a fixed number or the number of lands the caster controls.
    /// Only a prohibition on casting spells can use this filter. For an X spell, it compares
    /// the mana value of the face being cast with the proposed X (see [CR 202.3e]).
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    ManaValueGreaterThan(&'static crate::Amount),
    /// Mana value less than or equal to an evaluated amount: Mockingbird's "creature on the
    /// battlefield with mana value less than or equal to the amount of mana spent to cast this
    /// creature", or Wrath of the Skies's "with mana value less than or equal to the amount of
    /// {E} paid this way".
    ManaValueAtMostOf(&'static crate::Amount),
    /// Its printed mana cost is exactly one of these, as Urza's Saga's "artifact card with
    /// mana cost {0} or {1}" says ([CR 202.1a]): "The mana cost of an object represents what
    /// a player must spend from their mana pool to cast that card." This is no test of mana
    /// value: a card whose cost is {U} or {X} is not one of {0} and {1}, and a card with no
    /// mana cost has none to compare ([CR 202.1b]): "Some objects have no mana cost." The
    /// cost is the object's copiable one, so a copy has the cost of what it copies.
    ///
    /// [CR 202.1a]: https://yawgatog.com/resources/magic-rules/#R2021a
    /// [CR 202.1b]: https://yawgatog.com/resources/magic-rules/#R2021b
    ManaCostIs(&'static [crate::mana::ManaCost]),
    Not(&'static Filter),
    All(&'static [Filter]),
    AnyOf(&'static [Filter]),
    /// Is in this zone: "in your graveyard", with [`Filter::Whose`] for whose. A filter that
    /// only names objects in a zone needs none, so only an effect that reaches every zone
    /// ([`crate::Objects::Everywhere`]) says one.
    InZone(Zone),
    /// Is currently attacking. This includes creatures that entered the battlefield
    /// attacking and ends when the creature leaves combat.
    Attacking,
    /// An attacking creature that no creature blocked, as ninjutsu's cost names it
    /// ([CR 509.1h]): "An attacking creature with one or more creatures declared as blockers
    /// for it becomes a blocked creature; one with no creatures declared as blockers for it
    /// becomes an unblocked creature." Nothing is unblocked before blockers are declared, so
    /// only the declare blockers, combat damage and end of combat steps have any.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    Unblocked,
    /// Toughness N or less. A permanent's toughness is derived after continuous effects
    /// ([CR 613.4](https://yawgatog.com/resources/magic-rules/#R6134)): "Within layer 7,
    /// apply effects in a series of sublayers in the order described below." Elsewhere,
    /// the filter reads the face's toughness.
    ToughnessAtMost(i8),
    /// Entered the battlefield this turn and is still the same permanent.
    EnteredThisTurn,
    /// Power N or greater, as casualty's "a creature with power N or greater" and Ruthless
    /// Technomancer's "a creature with power 2 or greater" say. It reads power as
    /// [`Filter::PowerAtMost`] does.
    PowerAtLeast(i8),
    /// Power less than the power of the object the filter is printed on, as mentor's "target
    /// attacking creature with power less than this creature's power" ([CR 702.134a]) and
    /// Wildwood Mentor's and Tajic, Legion's Edge's "lesser power" say. The power is read as
    /// [`Filter::ManaValueAtMostPower`] reads it: whenever the filter is, so a target whose
    /// power has risen to the source's is illegal as the ability resolves (see [CR 608.2b]),
    /// and the source's last known power once it has left the battlefield. Only a target's
    /// filter says it, and never beside [`Filter::ManaValueAtMostX`].
    ///
    /// [CR 702.134a]: https://yawgatog.com/resources/magic-rules/#R702134a
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    PowerLessThanThis,
    /// Is renowned ([CR 702.112b]): "Renowned is a designation that has no rules meaning other
    /// than to act as a marker that the renown ability and other spells and abilities can
    /// identify." Only a permanent can be, as Enshrouding Mist's "If it's renowned" and
    /// Consul's Lieutenant's "renowned" ask; a card in any other zone never passes.
    ///
    /// [CR 702.112b]: https://yawgatog.com/resources/magic-rules/#R702112b
    Renowned,
    /// Is a creature paired with no other by soulbond (see CR 702.95d), as soulbond's "another
    /// unpaired creature you control" says. A card in any other zone is never paired.
    Unpaired,
    /// Is the Ring-bearer of one of these players ([CR 701.54e]): "...“is your Ring-bearer”
    /// means “is on the battlefield under your control and has the Ring-bearer designation.”"
    /// The designation is the player's own, so a Ring-bearer another player took control of
    /// passes for nobody. The Ring's emblem and Frodo Baggins's "As long as Frodo Baggins is
    /// your Ring-bearer" ask it.
    ///
    /// [CR 701.54e]: https://yawgatog.com/resources/magic-rules/#R70154e
    RingBearer(&'static Players),
    /// Is a face-down permanent ([`crate::FaceIx::is_face_down`]): Ixidron's "face-down
    /// creatures" and Expose the Culprit's "target face-down creature";
    /// `Filter::Not(&Filter::FaceDown)` is Whisperwood Elemental's "face-up". A card in any
    /// other zone than the battlefield never passes.
    FaceDown,
    /// Is saddled ([CR 702.171b]): "Saddled is a designation that has no rules meaning other
    /// than to act as a marker that spells and abilities can identify." Only a permanent can
    /// be, until end of turn, as Caustic Bronco's "if this creature isn't saddled", Guardian
    /// Sunmare's "attacks while saddled" and District Mascot's ask; a card in any other zone
    /// never passes.
    ///
    /// [CR 702.171b]: https://yawgatog.com/resources/magic-rules/#R702171b
    Saddled,
    /// A blocking creature ([CR 509.1g]): "Each chosen creature still controlled by the
    /// defending player becomes a blocking creature. ... It remains a blocking creature until
    /// it's removed from combat or the combat phase ends, whichever comes first."
    /// Righteousness's "target blocking creature", Eiganjo, Seat of the Empire's "attacking or
    /// blocking creature" (with [`Filter::Attacking`] in an [`Filter::AnyOf`]), and rampage's
    /// "for each creature blocking it".
    ///
    /// [CR 509.1g]: https://yawgatog.com/resources/magic-rules/#R5091g
    Blocking,
    /// A blocked creature ([CR 509.1h]): "A creature remains blocked even if all the creatures
    /// blocking it are removed from combat." An attacker that had a blocker declared for it
    /// stays blocked until it leaves combat or combat ends, as Smite's "target blocked
    /// creature" says. [`Filter::Unblocked`] is the attacker no blocker was declared for.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    Blocked,
}

mod queries;

impl Filter {
    /// Whether this filter includes a comparison that can cap the X of a spell being cast.
    pub fn has_cast_mana_value_limit(&self) -> bool {
        matches!(self, Filter::ManaValueGreaterThan(_))
            || if let Filter::All(filters) | Filter::AnyOf(filters) = self {
                filters.iter().any(Self::has_cast_mana_value_limit)
            } else {
                false
            }
    }

    /// Has `subtype`, as the card's text prints it.
    #[allow(non_snake_case)]
    #[inline]
    pub const fn Subtype(subtype: Subtype) -> Filter {
        Filter::SubtypeWord(SubtypeWord::new(subtype))
    }

    /// Is at least one of `colors`, as the card's text prints them.
    #[allow(non_snake_case)]
    #[inline]
    pub const fn Colors(colors: Colors) -> Filter {
        Filter::ColorWords(ColorWords::new(colors))
    }
}
