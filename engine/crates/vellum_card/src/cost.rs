//! Costs: what activating an ability takes, and the alternative and additional costs a spell
//! may be cast with.

use crate::counter::CounterKind;
use crate::effect::{Amount, Objects};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::ManaCost;

mod casting;
mod counter_parts;
mod parts;
mod x;
pub use casting::{
    BARGAIN_PARTS, CASUALTY_PARTS, CONSPIRE_PARTS, COPY_ON_CAST, CastWindow, CastingKind,
    CastingKinds, CastingOption, Castings, CostKeyword, ESCAPE_EXILES, GrantedKeyword,
    GraveyardGrant, KeyedGrant, KeyedGrants, OptionKind, OptionTrigger, RETRACE_PARTS, ReducedBy,
    ReducingKeyword, RewritingKeyword,
};
use parts::{BLIGHT, CREW, EVIDENCE, LOYALTY, STATION};

/// A cost ([CR 118.1](https://yawgatog.com/resources/magic-rules/#R1181)): "A cost is an
/// action or payment necessary to take another action or to stop another action from taking
/// place." Mana, and the parts that are paid some other way, in the order the card prints
/// them. An activation cost is one
/// ([CR 602.1a](https://yawgatog.com/resources/magic-rules/#R6021a)): "The activation cost
/// is everything before the colon (:)."
///
/// An ability holds its cost, and the engine reads every ability of a face for each decision
/// it builds. So the parts lie behind a reference, and a cost keeps which kinds of part it
/// has, found as it is built: most costs have none, and what the engine asks of every cost
/// (does it tap its source?) is then one bit, with no part read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cost {
    pub mana: ManaCost,
    parts: &'static [CostPart],
    /// A bit of [`kinds`] for each kind of part among `parts`.
    kinds: u8,
}

/// The kinds of part a [`Cost`] says it has.
mod kinds {
    pub(super) const TAP: u8 = 1 << 0;
    pub(super) const SACRIFICE: u8 = 1 << 1;
    pub(super) const DISCARD: u8 = 1 << 2;
    /// Another thing done to the object the cost is on.
    pub(super) const THIS: u8 = 1 << 3;
    pub(super) const LOYALTY: u8 = 1 << 4;
    pub(super) const CHOSEN: u8 = 1 << 5;
    /// A payment of life or player counters, a choice of costs, or a mill.
    pub(super) const OTHER: u8 = 1 << 6;
    /// Discarding the whole hand.
    pub(super) const HAND: u8 = 1 << 7;
}

/// One part of a cost that is not mana: what is done, and to what.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CostPart {
    /// Done to the object the cost is on: "{T}", "Sacrifice this artifact", "Discard this
    /// card", "Remove a story counter from this artifact".
    This(CostAction),
    /// Done to objects the player paying chooses: "Sacrifice a creature", "Exile six cards
    /// from your graveyard", crew's "Tap any number of other untapped creatures you control
    /// with total power N or greater".
    Chosen(CostAction, Chosen),
    /// A loyalty ability's cost: loyalty counters to put on (positive) or remove (negative)
    /// ([CR 606.4](https://yawgatog.com/resources/magic-rules/#R6064)): "The cost to activate
    /// a loyalty ability of a permanent is to put on or remove from that permanent a certain
    /// number of loyalty counters". `Loyalty(0)` is a loyalty ability's cost too.
    Loyalty(i8),
    /// "Pay N life" ([CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)): "If a
    /// player pays life, the payment is subtracted from their life total".
    Life(u8),
    /// "Pay life equal to [amount]" ([CR 119.4]), worked out as the cost is asked for: the ward
    /// of Raubahn, Bull of Ala Mhigo, "Ward—Pay life equal to Raubahn's power." An amount
    /// below 0 is 0 ([CR 107.1b]): "If a calculation that would determine the result of an
    /// effect yields a negative number, zero is used instead". It is a cost of ward alone.
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    LifeFor(&'static Amount),
    /// "Pay X life", for the one X of the activated ability it is in, which an {X} in its mana
    /// announces too ([CR 107.3a]): "If a spell or activated ability has a mana cost, alternative
    /// cost, additional cost, and/or activation cost with an {X}, [-X], or X in it, and the value
    /// of X isn't defined by the text of that spell or ability, the controller of that spell or
    /// ability chooses and announces the value of X as part of casting the spell or activating
    /// the ability." X is at most the player's life ([CR 118.3]): "a player with only 1 life
    /// can’t pay a cost of 2 life". Krumar Initiate.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    LifeX,
    /// "Pay {1} for each [counted object]": as much generic mana as the amount says when the
    /// cost is asked for, as Swallowed by Leviathan's "unless its controller pays {1} for each
    /// card in your graveyard" counts after its surveil. Only an effect asks for it, as it
    /// resolves ([CR 118.12]): "The action [do something] is a cost, paid when the spell or
    /// ability resolves."
    ///
    /// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
    GenericFor(&'static Amount),
    /// One of these costs, as its payer chooses: "reveal an Elemental card from your hand or
    /// pay {3}". Wild Unraveling and Bogslither's Embrace let their caster blight or pay
    /// mana. Forage also uses a choice of costs
    /// ([CR 701.61a](https://yawgatog.com/resources/magic-rules/#R70161a)): "To forage means
    /// 'Exile three cards from your graveyard or sacrifice a Food.'"
    OneOf(&'static [Cost]),
    /// "Discard your hand": every card in the hand of the player paying, each moved as
    /// discarding moves a card ([CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a)):
    /// "To discard a card, move it from its owner's hand to that player's graveyard." No card
    /// is chosen, and an empty hand pays it.
    DiscardHand,
    /// Pay by removing this many counters of the given kind from the payer.
    PayCounters(CounterKind, u8),
    /// "Pay an amount of {E} equal to [amount]": as many of the payer's own counters of the kind
    /// as the amount says when the cost is asked for. "To pay {E}, a player removes one energy
    /// counter from themselves" ([CR 107.14]). Only an effect asks for it, as it resolves
    /// ([CR 118.12]), so an optional payment and an [`crate::Effect::Unless`] take it, and no
    /// spell or activated ability does. An amount of 0 is still asked for ([CR 118.5]): "The
    /// action necessary for a player to pay such a cost is the player's acknowledgment that they
    /// are paying it."
    ///
    /// [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
    /// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
    /// [CR 118.5]: https://yawgatog.com/resources/magic-rules/#R1185
    PayCountersFor(CounterKind, &'static Amount),
    /// "Pay X {E}", for the one X of the activated ability it is in, which its controller
    /// announces as they activate it ([CR 107.3a]). X is at most the number of these counters the
    /// player has ([CR 118.3]): "A player can't pay a cost without having the necessary resources
    /// to pay it fully." It is a cost of an activated ability alone.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    PayCountersX(CounterKind),
    /// "Mill N cards" as a cost: the top N cards of the payer's library put into their
    /// graveyard ([CR 701.17a]): "For a player to mill a number of cards, that player puts that
    /// many cards from the top of their library into their graveyard." It can't be paid with
    /// fewer cards in the library ([CR 701.17b]): "the player can't pay a cost that includes
    /// milling a number of cards greater than the number of cards in their library." It moves
    /// cards from the library to a public zone, so it is paid after the other parts
    /// ([CR 601.2h]), and an ability with it is never a mana ability ([CR 605.1a]). Millikin's
    /// and Deranged Assistant's "{T}, Mill a card: Add {C}.", Rot Farm Skeleton's "Mill four
    /// cards".
    ///
    /// [CR 701.17a]: https://yawgatog.com/resources/magic-rules/#R70117a
    /// [CR 701.17b]: https://yawgatog.com/resources/magic-rules/#R70117b
    /// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    Mill(u8),
    /// Craft's materials ([CR 702.167a]): "Exile [materials] from among permanents you control
    /// and/or cards in your graveyard". The objects are chosen from both zones together
    /// ([`Chosen::materials`]), and each one exiled is linked to the object the cost is on, as
    /// that object is (see [CR 702.167c]): "An ability of a permanent may refer to the exiled
    /// cards used to craft it." Tithing Blade's "Craft with creature", Altar of the Wretched's
    /// "Craft with one or more creatures" and Clay-Fired Bricks's "Craft with artifact".
    ///
    /// [CR 702.167a]: https://yawgatog.com/resources/magic-rules/#R702167a
    /// [CR 702.167c]: https://yawgatog.com/resources/magic-rules/#R702167c
    Materials(Chosen),
    /// "Discard a card at random" as a cost: this many cards of the payer's hand, picked at
    /// random ([CR 701.9b]): "Some effects, however, require a random discard or allow another
    /// player to choose which card is discarded." A hand with fewer cards can't pay it
    /// ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay
    /// it fully." Only ward takes it ([`crate::Ability::ward`]): Alpharael, Stonechosen's
    /// "Ward—Discard a card at random."
    ///
    /// [CR 701.9b]: https://yawgatog.com/resources/magic-rules/#R7019b
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    DiscardAtRandom(u8),
    /// Done to the permanent whose static ability grants this ability, in an ability an
    /// Equipment gives the equipped creature: "Exile The Dominion Bracelet", "Tap Fishing
    /// Pole". The name refers only to that object ([CR 201.5a]): "the name refers only to the
    /// specific object which is that first ability's source." It can't be paid once that
    /// permanent has left the battlefield, grants the ability to another object instead or, for
    /// a tap, is tapped already ([CR 118.3]). Only [`CostAction::Exile`] and
    /// [`CostAction::Tap`] are paid.
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    /// [CR 201.5a]: https://yawgatog.com/resources/magic-rules/#R2015a
    Granter(CostAction),
    /// "Choose a creature you control or a warped creature card you own in exile": one of these
    /// objects, to which nothing happens as the cost is paid ([CR 118.1]): "To pay a cost, a
    /// player carries out the instructions specified by the spell, ability, or effect that
    /// contains that cost." It is chosen, not targeted ([CR 115.10a]): "Just because an object
    /// or player is being affected by a spell or ability doesn't make that object or player a
    /// target of that spell or ability." The objects are an [`Objects::All`] of one zone or an
    /// [`Objects::And`] of them, read for the player paying, and the effect names the one
    /// chosen as [`Objects::Paid`] of [`CostAction::Choose`]. Close Encounter has it. A card
    /// chosen in the payer's hand is revealed to every player and stays there, as Monstrous
    /// Emergence's "choose a creature you control or reveal a creature card from your hand" says.
    ///
    /// [CR 118.1]: https://yawgatog.com/resources/magic-rules/#R1181
    /// [CR 115.10a]: https://yawgatog.com/resources/magic-rules/#R11510a
    Choose(&'static Objects),
    /// "Behold a [quality]" ([CR 701.4a]): "Reveal a [quality] card from your hand or choose a
    /// [quality] permanent you control on the battlefield." The payer picks one object of either
    /// kind. A card is shown to every player and stays in the hand; a permanent is only chosen,
    /// so it is neither targeted, tapped nor changed. The filter is the quality, tested as the
    /// player beholds and never again ([CR 701.4b]), so "if a Dragon was beheld" asks whether
    /// the cost was paid ([`crate::Condition::Paid`]). Osseous Exhale.
    ///
    /// [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a
    /// [CR 701.4b]: https://yawgatog.com/resources/magic-rules/#R7014b
    Behold(&'static Filter),
}

/// What paying a cost part does to an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CostAction {
    /// [CR 701.26a](https://yawgatog.com/resources/magic-rules/#R70126a): "To tap a
    /// permanent, turn it sideways from an upright position. Only untapped permanents can be
    /// tapped." Of the object the cost is on, the tap symbol
    /// ([CR 107.5](https://yawgatog.com/resources/magic-rules/#R1075)): "The tap symbol in an
    /// activation cost means 'Tap this permanent.'"
    Tap,
    /// Of the object the cost is on, the untap symbol ([CR 107.6]): "The untap symbol in an
    /// activation cost means 'Untap this permanent.' A permanent that's already untapped can't
    /// be untapped again to pay the cost." Silkbind Faerie's "{1}{W/U}, {Q}: Tap target
    /// creature." and Pili-Pala's "{2}, {Q}: Add one mana of any color."
    ///
    /// [CR 107.6]: https://yawgatog.com/resources/magic-rules/#R1076
    Untap,
    /// [CR 701.21a](https://yawgatog.com/resources/magic-rules/#R70121a): "To sacrifice a
    /// permanent, its controller moves it from the battlefield directly to its owner's
    /// graveyard."
    Sacrifice,
    /// [CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a): "To discard a card,
    /// move it from its owner's hand to that player's graveyard." Only a card in a hand can
    /// be discarded, so an ability that discards the card it is on is activated from its
    /// owner's hand, as cycling is.
    Discard,
    /// [CR 701.13a](https://yawgatog.com/resources/magic-rules/#R70113a): "To exile an
    /// object, move it to the exile zone from wherever it is."
    Exile,
    /// [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a): "To reveal a card,
    /// show that card to all players for a brief time."
    Reveal,
    /// "Remove a [kind] counter from" it, or with no kind "Remove a counter from" it, as Loch
    /// Mare's and Flitterwing Nuisance's: a counter of any kind, which its player chooses as
    /// they pay where it has more than one kind (CR 601.2h). Of chosen permanents, one counter
    /// for each pick, and the same permanent may be picked again
    /// ([`CostPart::remove_counters_among`], [`CostPart::remove_any_counters_among`]).
    RemoveCounter(Option<CounterKind>),
    /// Return a permanent to its owner's hand.
    ReturnToHand,
    /// "Remove N [kind] counters from" it, for N of 2 or more ([`CostAction::RemoveCounter`]
    /// is the one-counter form). It can be paid only if the object has N counters of the kind
    /// ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay
    /// it fully." Experiment One's "Remove two +1/+1 counters from this creature", Mindless
    /// Automaton's and Golem Foundry's "Remove three charge counters from this artifact".
    ///
    /// With no kind, N counters of any kinds in total, chosen one at a time, as Loch Mare's
    /// "Remove two counters from this creature".
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    RemoveCounters(Option<CounterKind>, u8),
    /// "Put N [kind] counters on" it: every counter on the one object chosen, as blight's
    /// ([CR 701.68a](https://yawgatog.com/resources/magic-rules/#R70168a)): "To “blight N”
    /// means to put N -1/-1 counters on a creature you control." Wild Unraveling and
    /// Bogslither's Embrace both offer blight as a cost.
    PutCounters(CounterKind, u8),
    /// "Choose" it, and nothing more ([`CostPart::Choose`]).
    Choose,
    /// "Exert [this]" ([CR 701.43a]): "To exert a permanent, you choose to have it not untap
    /// during your next untap step." It is done to the object the cost is on, as Basri,
    /// Tomorrow's Champion's "{W}, {T}, Exert Basri" does. It can always be paid
    /// ([CR 701.43b]): "A permanent can be exerted even if it’s not tapped or has already been
    /// exerted in a turn." The optional exert of an attacking creature is
    /// [`crate::Ability::exert`].
    ///
    /// [CR 701.43a]: https://yawgatog.com/resources/magic-rules/#R70143a
    /// [CR 701.43b]: https://yawgatog.com/resources/magic-rules/#R70143b
    Exert,
}

/// The objects a cost part is paid with, which the player paying chooses as they pay
/// ([CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h)): "The player pays the
/// total cost."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chosen {
    /// Where they are: permanents the player controls for the battlefield, and for a hand
    /// or a graveyard the cards in the player's own.
    pub zone: Zone,
    /// Which of the objects there may pay.
    pub filter: Filter,
    /// "Another", "other": never the object the cost is on.
    pub other: bool,
    /// How many.
    pub measure: Measure,
}

/// How many objects pay a cost part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Measure {
    /// This many.
    Count(u8),
    /// Any number with at least this much total power, as crew's
    /// ([CR 702.122a](https://yawgatog.com/resources/magic-rules/#R702122a)): "'Crew N' means
    /// 'Tap any number of other untapped creatures you control with total power N or
    /// greater: This permanent becomes an artifact creature until end of turn.'"
    TotalPower(u8),
    /// Any number up to this, each rather than one generic mana of the cost, as a
    /// waterbend cost's
    /// ([CR 701.67a](https://yawgatog.com/resources/magic-rules/#R70167a)): "'Waterbend
    /// [cost]' means 'Pay [cost]. For each generic mana in that cost, you may tap an untapped
    /// artifact or creature you control rather than pay that mana.'" Only that much may be
    /// paid by tapping ([CR 701.67b](https://yawgatog.com/resources/magic-rules/#R70167b)):
    /// "the alternate method to pay for mana described in rule 701.67a may be used only to
    /// pay for the amount of generic mana in the waterbend cost".
    ForGeneric(u8),
    /// [`Measure::ForGeneric`] of the X announced for the spell or ability, as "Waterbend {X}"
    /// has it ([`CostPart::waterbend_x`]).
    ForGenericX,
    /// Any number, each rather than one mana of the total cost: one generic mana, or one
    /// colored mana of a color the object has, as convoke's
    /// ([CR 702.51a](https://yawgatog.com/resources/magic-rules/#R70251a)): "For each colored
    /// mana in this spell's total cost, you may tap an untapped creature of that color you
    /// control rather than pay that mana. For each generic mana in this spell's total cost,
    /// you may tap an untapped creature you control rather than pay that mana." An object
    /// never pays a colorless symbol ({C}) this way. The part an ability's cost lists
    /// ([`CostPart::creatures_pay_mana`]) says "for each mana", so there an object of any color
    /// pays a colored mana.
    ForMana,
    /// Any number with at least this many card types among them, as Nethergoyf's escape
    /// cost: "Exile any number of other cards from your graveyard with four or more card
    /// types among them." A card of two types counts for both
    /// (see [CR 205.2b](https://yawgatog.com/resources/magic-rules/#R2052b)).
    CardTypes(u8),
    /// This many or more, as Altar of the Wretched's craft materials "one or more creatures"
    /// and Radiant Lotus's "Sacrifice one or more artifacts". An effect of an activated ability
    /// reads how many its player took as the count of [`Objects::Paid`].
    AtLeast(u8),
    /// Any number up to this, none included, as harmonize's "tapping up to one untapped
    /// creature you control" (Mammoth Bellow, Channeled Dragonfire).
    UpTo(u8),
    /// Exactly the X announced for the ability, none included: "Tap X untapped artifacts you
    /// control" and "Exile X artifact cards from your graveyard" ([CR 107.3a]): "If a spell or
    /// activated ability has a mana cost, alternative
    /// cost, additional cost, and/or activation cost with an {X}, [-X], or X in it, and the
    /// value of X isn't defined by the text of that spell or ability, the controller of that
    /// spell or ability chooses and announces the value of X". X is at most the number of
    /// objects that could pay ([`CostPart::tap_x`], [`CostPart::exile_x_from_graveyard`]).
    /// Secluded Starforge and Winter, Cursed Rider.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    ExactlyX,
    /// Any number with at least this much total mana value, as collecting evidence
    /// ([CR 701.59a]): "To “collect evidence N” means to exile any number of cards from your
    /// graveyard with total mana value N or greater." Forensic Researcher's "{T}, Collect
    /// evidence 3" and Sample Collector's "you may collect evidence 3" ([`CostPart::collect_evidence`]).
    ///
    /// [CR 701.59a]: https://yawgatog.com/resources/magic-rules/#R70159a
    TotalManaValue(u8),
}

impl Chosen {
    /// Craft's materials ([`CostPart::Materials`]): `measure` of the objects `filter` accepts
    /// among the permanents the player controls and the cards in their graveyard, never the
    /// object the cost is on. Materials named by a card type or subtype alone may be either
    /// (see [CR 702.167b](https://yawgatog.com/resources/magic-rules/#R702167b)): "If an object
    /// in the [materials] of a craft ability is described using only a card type or subtype without the word
    /// “card,” it refers to either a permanent on the battlefield that is that type or subtype
    /// or a card in a graveyard that is that type or subtype." `zone` is the graveyard, whose
    /// cards are offered first; the part says the battlefield too.
    pub const fn materials(filter: Filter, measure: Measure) -> Chosen {
        Chosen {
            zone: Zone::Graveyard,
            filter,
            other: true,
            measure,
        }
    }
}

impl Cost {
    pub const NONE: Cost = Cost::of(ManaCost::NONE, &[]);
    pub const TAP: Cost = Cost::of_parts(&[CostPart::TAP]);

    /// A cost of mana only.
    pub const fn mana(mana: ManaCost) -> Cost {
        Cost::of(mana, &[])
    }

    /// A cost of no mana and one part.
    pub const fn part(part: &'static CostPart) -> Cost {
        Cost::of_parts(std::slice::from_ref(part))
    }

    /// A cost of no mana: these parts, in the order printed.
    pub const fn of_parts(parts: &'static [CostPart]) -> Cost {
        Cost::of(ManaCost::NONE, parts)
    }

    /// Mana and parts, in the order printed.
    pub const fn of(mana: ManaCost, parts: &'static [CostPart]) -> Cost {
        let mut kinds = 0;
        let mut i = 0;
        while i < parts.len() {
            kinds |= match parts[i] {
                CostPart::This(CostAction::Tap) => kinds::TAP,
                CostPart::This(CostAction::Sacrifice) => kinds::SACRIFICE,
                CostPart::This(CostAction::Discard) => kinds::DISCARD,
                CostPart::This(_) => kinds::THIS,
                CostPart::Loyalty(_) => kinds::LOYALTY,
                CostPart::Chosen(..) | CostPart::Materials(_) | CostPart::Choose(_) => {
                    kinds::CHOSEN
                }
                CostPart::Life(_)
                | CostPart::LifeFor(_)
                | CostPart::LifeX
                | CostPart::GenericFor(_)
                | CostPart::PayCounters(..)
                | CostPart::PayCountersFor(..)
                | CostPart::PayCountersX(_)
                | CostPart::OneOf(_)
                | CostPart::Mill(_)
                | CostPart::DiscardAtRandom(_)
                | CostPart::Granter(_)
                | CostPart::Behold(_) => kinds::OTHER,
                CostPart::DiscardHand => kinds::HAND,
            };
            i += 1;
        }
        Cost { mana, parts, kinds }
    }

    /// The N of a cost that is "waterbend {N}" and nothing more, as "unless you waterbend {2}"
    /// and "Ward—Waterbend {4}" have it: N generic mana and [`CostPart::waterbend`] of as much.
    pub const fn waterbends(&self) -> Option<u8> {
        let mana = ManaCost {
            generic: 0,
            ..self.mana
        };
        let mut symbols = 0;
        let mut i = 0;
        while i < mana.symbols.len() {
            symbols += mana.symbols[i] as u16;
            i += 1;
        }
        match self.parts {
            [part] if symbols == 0 && mana.x == 0 && mana.hybrid.is_empty() => {
                match part.taps_for_generic() {
                    Some(n) if n > 0 && n == self.mana.generic => Some(n),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// A loyalty ability's cost.
    pub const fn loyalty(n: i8) -> Cost {
        Cost::of_parts(&LOYALTY[n.to_ne_bytes()[0] as usize])
    }

    /// Crew N's cost (CR 702.122a).
    pub const fn crew(n: u8) -> Cost {
        Cost::of_parts(&CREW[n as usize])
    }

    /// Blight N's cost (CR 701.68a), as Wild Unraveling's "blight 2 or pay {1}" and Auntie Ool,
    /// Cursewretch's "Ward—Blight 2" have it.
    pub const fn blight(n: u8) -> Cost {
        Cost::of_parts(&BLIGHT[n as usize])
    }

    /// Saddle N's cost ([CR 702.171a]): "Tap any number of other untapped creatures you
    /// control with total power N or greater", crew's, whose ability says which it is
    /// ([`crate::Ability::saddle`]). Caustic Bronco and Guardian Sunmare list saddle costs.
    ///
    /// [CR 702.171a]: https://yawgatog.com/resources/magic-rules/#R702171a
    pub const fn saddle(n: u8) -> Cost {
        Cost::of_parts(&CREW[n as usize])
    }

    /// Collect evidence N's cost (CR 701.59a), alone: "Collect evidence 3", or the payment of
    /// "you may collect evidence 3" ([`crate::prelude::may_pay_cost`]).
    pub const fn collect_evidence(n: u8) -> Cost {
        Cost::of_parts(&EVIDENCE[n as usize])
    }

    /// Station's cost (CR 702.184a), as Warmaker Gunship and Adagia, Windswept Bastion have.
    pub const fn station() -> Cost {
        Cost::of_parts(&STATION)
    }

    /// Whether a part exiles or taps the permanent that granted the ability
    /// ([`CostPart::Granter`]).
    #[inline]
    pub fn takes_granter(&self) -> bool {
        self.kinds & kinds::OTHER != 0
            && (self.parts.iter()).any(|part| matches!(part, CostPart::Granter(_)))
    }

    /// Its parts that are not mana, in the order printed.
    #[inline]
    pub const fn parts(&self) -> &'static [CostPart] {
        self.parts
    }

    /// Whether paying it does `action` to the object it is on.
    #[inline]
    pub fn does(&self, action: CostAction) -> bool {
        match action {
            CostAction::Tap => self.kinds & kinds::TAP != 0,
            CostAction::Sacrifice => self.kinds & kinds::SACRIFICE != 0,
            CostAction::Discard => self.kinds & kinds::DISCARD != 0,
            CostAction::Untap
            | CostAction::Exile
            | CostAction::Reveal
            | CostAction::RemoveCounter(_)
            | CostAction::RemoveCounters(..)
            | CostAction::PutCounters(..)
            | CostAction::Choose
            | CostAction::Exert
            | CostAction::ReturnToHand => {
                self.kinds & kinds::THIS != 0
                    && self
                        .parts
                        .iter()
                        .any(|part| matches!(part, CostPart::This(done) if *done == action))
            }
        }
    }

    /// Whether paying it untaps the object it is on ({Q}, CR 107.6). Such an ability can be
    /// activated only while that object is tapped, so the mana solver never offers it as a
    /// source to tap.
    #[inline]
    pub fn untaps(&self) -> bool {
        self.does(CostAction::Untap)
    }

    /// The cards it mills from its payer's library ([`CostPart::Mill`]), if it mills any.
    #[inline]
    pub fn mills(&self) -> Option<u8> {
        if !self.pays_player_resources_or_chooses() {
            return None;
        }
        self.parts.iter().find_map(|part| {
            if let CostPart::Mill(n) = part {
                Some(*n)
            } else {
                None
            }
        })
    }

    /// Whether it is a loyalty ability's cost
    /// ([CR 606.1](https://yawgatog.com/resources/magic-rules/#R6061)).
    #[inline]
    pub const fn is_loyalty(&self) -> bool {
        self.kinds & kinds::LOYALTY != 0
    }

    /// Whether it has a part paid with objects its player chooses ([`CostPart::Chosen`]).
    #[inline]
    pub const fn chooses(&self) -> bool {
        self.kinds & kinds::CHOSEN != 0
    }

    /// The chosen permanent or permanents a sacrifice part takes.
    pub fn chosen_sacrifice(&self) -> Option<&'static Chosen> {
        self.chooses().then(|| {
            self.parts.iter().find_map(|part| {
                let CostPart::Chosen(CostAction::Sacrifice, chosen) = part else {
                    return None;
                };
                Some(chosen)
            })
        })?
    }

    /// The chosen permanent or permanents a return-to-hand part takes, as ninjutsu's does.
    pub fn chosen_return(&self) -> Option<&'static Chosen> {
        self.chooses().then(|| {
            self.parts.iter().find_map(|part| {
                let CostPart::Chosen(CostAction::ReturnToHand, chosen) = part else {
                    return None;
                };
                Some(chosen)
            })
        })?
    }

    /// The chosen permanent or permanents an exile part takes from the battlefield, as
    /// harness's "Exile a creature you control" does. Permanents that pay rather than mana are
    /// not among them.
    pub fn chosen_exile(&self) -> Option<&'static Chosen> {
        self.chooses().then(|| {
            self.parts.iter().find_map(|part| {
                let CostPart::Chosen(CostAction::Exile, chosen) = part else {
                    return None;
                };
                (chosen.zone == Zone::Battlefield
                    && !matches!(
                        chosen.measure,
                        Measure::ForGeneric(_) | Measure::ForGenericX | Measure::ForMana
                    ))
                .then_some(chosen)
            })
        })?
    }

    /// Whether paying it may move a permanent its player chooses off the battlefield (a
    /// sacrifice, an exile, a return to hand, craft's materials, or a choice of costs with one
    /// of them) or take counters from permanents they choose. That permanent may make
    /// the mana first ([CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g): "Mana
    /// abilities must be activated before costs are paid."), so such a cost pays its mana
    /// before its other parts.
    #[inline]
    pub fn moves_chosen(&self) -> bool {
        (self.chooses() || self.pays_player_resources_or_chooses())
            && self.parts.iter().any(|part| match part {
                // Every action is named, so a new one must say whether it moves a permanent.
                CostPart::Chosen(action, _) => match action {
                    CostAction::Sacrifice
                    | CostAction::ReturnToHand
                    | CostAction::RemoveCounter(_) => true,
                    CostAction::Exile => self.chosen_exile().is_some(),
                    CostAction::Tap
                    | CostAction::Untap
                    | CostAction::Discard
                    | CostAction::Reveal
                    | CostAction::RemoveCounters(..)
                    | CostAction::PutCounters(..)
                    | CostAction::Choose
                    | CostAction::Exert => false,
                },
                CostPart::Materials(_) => true,
                CostPart::OneOf(costs) => Self::some_moves_chosen(costs),
                CostPart::This(_)
                | CostPart::Loyalty(_)
                | CostPart::Life(_)
                | CostPart::PayCounters(..)
                | CostPart::PayCountersFor(..)
                | CostPart::PayCountersX(_)
                | CostPart::DiscardHand
                | CostPart::Mill(_)
                | CostPart::LifeFor(_)
                | CostPart::LifeX
                | CostPart::GenericFor(_)
                | CostPart::DiscardAtRandom(_)
                | CostPart::Granter(_)
                | CostPart::Choose(_)
                | CostPart::Behold(_) => false,
            })
    }

    /// [`Self::moves_chosen`] of any of `costs`, the alternatives of a choice of costs. Out of
    /// line, so that the question stays small for the costs with no choice.
    #[cold]
    #[inline(never)]
    fn some_moves_chosen(costs: &[Self]) -> bool {
        costs.iter().any(Self::moves_chosen)
    }

    /// Whether paying it may take cards from its payer's graveyard ([`CostPart::takes_from`]).
    pub fn takes_from_graveyard(&self) -> bool {
        (self.chooses() || self.pays_player_resources_or_chooses())
            && (self.parts.iter()).any(|part| part.takes_from(Zone::Graveyard))
    }

    /// The materials a craft cost takes ([`CostPart::Materials`]).
    pub fn materials(&self) -> Option<&'static Chosen> {
        self.chooses().then(|| {
            self.parts.iter().find_map(|part| {
                let CostPart::Materials(chosen) = part else {
                    return None;
                };
                Some(chosen)
            })
        })?
    }

    /// Whether it has a payment of life, player counters, a choice of costs or a mill
    /// ([`CostPart::Life`], [`CostPart::OneOf`], [`CostPart::Mill`]): most costs have none, so
    /// a caller may skip looking at the parts.
    #[inline]
    pub const fn pays_player_resources_or_chooses(&self) -> bool {
        self.kinds & kinds::OTHER != 0
    }

    /// Whether a part discards cards the player chooses.
    pub fn discards_chosen(&self) -> bool {
        self.parts
            .iter()
            .any(|part| matches!(part, CostPart::Chosen(CostAction::Discard, _)))
    }

    /// Whether paying it discards the hand of the player paying ([`CostPart::DiscardHand`]).
    #[inline]
    pub const fn discards_hand(&self) -> bool {
        self.kinds & kinds::HAND != 0
    }

    /// The loyalty counters it puts on or removes, if it is a loyalty ability's (CR 606.4).
    #[inline]
    pub fn loyalty_change(&self) -> Option<i8> {
        if !self.is_loyalty() {
            return None;
        }
        self.parts.iter().find_map(|part| match part {
            CostPart::Loyalty(n) => Some(*n),
            CostPart::This(_)
            | CostPart::Chosen(..)
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::Mill(_)
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::Granter(_)
            | CostPart::Behold(_) => None,
        })
    }

    /// The kind and number of the counters it removes from the object it is on, if it
    /// removes any. No kind is counters of any kinds.
    #[inline]
    pub fn removes(&self) -> Option<(Option<CounterKind>, u8)> {
        if self.kinds & kinds::THIS == 0 {
            return None;
        }
        self.parts.iter().find_map(|part| match part {
            CostPart::This(CostAction::RemoveCounter(kind)) => Some((*kind, 1)),
            CostPart::This(CostAction::RemoveCounters(kind, n)) => Some((*kind, *n)),
            CostPart::This(_)
            | CostPart::Chosen(..)
            | CostPart::Loyalty(_)
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::Mill(_)
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::Granter(_)
            | CostPart::Behold(_) => None,
        })
    }

    /// The measure of the objects its player chooses to pay it with, if it has such a part:
    /// of the first one.
    #[inline]
    pub fn measure(&self) -> Option<Measure> {
        if !self.chooses() {
            return None;
        }
        self.parts.iter().find_map(|part| match part {
            CostPart::Chosen(_, chosen) | CostPart::Materials(chosen) => Some(chosen.measure),
            CostPart::Choose(_) => Some(Measure::Count(1)),
            CostPart::This(_)
            | CostPart::Loyalty(_)
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::OneOf(_)
            | CostPart::Mill(_)
            | CostPart::DiscardHand
            | CostPart::DiscardAtRandom(_)
            | CostPart::Granter(_)
            | CostPart::Behold(_) => None,
        })
    }
}
