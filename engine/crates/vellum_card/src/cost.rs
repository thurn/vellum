//! Costs: what activating an ability takes, and the alternative and additional costs a spell
//! may be cast with.

use crate::counter::CounterKind;
use crate::effect::{Amount, Objects};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::ManaCost;

mod action;
mod beheld;
mod casting;
mod counter_parts;
mod different_names;
mod either;
mod evidence;
mod granted;
mod library;
mod measure;
mod parts;
mod process;
mod to_attack;
mod untap;
mod x;
pub use action::{CostAction, Removed};
pub use beheld::Beheld;
pub use casting::{
    AddedBy, AddedGrant, AddedKeyword, AnyNumber, BARGAIN_PARTS, CASUALTY_PARTS, CASUALTY_X_COPIES,
    CASUALTY_X_PARTS, CONSPIRE_PARTS, COPY_ON_CAST, CastWindow, CastingKind, CastingKinds,
    CastingOption, Castings, CostKeyword, ESCAPE_EXILES, GrantedKeyword, KeyedGrant, KeyedGrants,
    KeyedPlace, OptionKind, OptionTrigger, RETRACE_PARTS, ReducedBy, ReducingKeyword,
    RewritingKeyword, TEAMWORK_PARTS, escape_exiles, foretell_cost_for_less, reduced_mana_cost,
};
pub use measure::Measure;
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
    /// "Spend only black mana on X." This restricts how the player pays for the {X} of the
    /// activation, or of the spell whose additional cost lists it, after reductions. The symbol still represents generic mana ([CR 107.4b]).
    ///
    /// [CR 107.4b]: https://yawgatog.com/resources/magic-rules/#R1074b
    SpendOnlyOnX(crate::ManaColor),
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
    /// effect yields a negative number, zero is used instead". It is a cost of ward, or the whole cost
    /// of an activated ability, as Hand of Vecna's "Equip—Pay 1 life for each card in your hand":
    /// the amount is then worked out as the ability is activated (see CR 601.2f).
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
    /// "An opponent gains 5 life": an opponent of the player paying, chosen as the cost is paid,
    /// gains that much. A player with no opponent who can gain life can't pay it
    /// ([CR 119.7](https://yawgatog.com/resources/magic-rules/#R1197)): "a cost that involves
    /// having that player gain life can't be paid".
    OpponentGainsLife(u8),
    /// "Each other player gains this much life" (see CR 119.7: none if one of them can't).
    EachOtherPlayerGainsLife(u8),
    /// "Have target opponent draw N cards": the targeted opponent draws that many cards.
    TargetOpponentDraws(u8),
    /// "Pay {1} for each [counted object]": as much generic mana as the amount says when the
    /// cost is asked for, as Swallowed by Leviathan's "unless its controller pays {1} for each
    /// card in your graveyard" counts after its surveil. Only an effect asks for it, as it
    /// resolves ([CR 118.12]): "The action [do something] is a cost, paid when the spell or
    /// ability resolves." An [`crate::Effect::MayPay`] offers it too: Relentless Dead's "you may
    /// pay {X}. If you do, return another target Zombie creature card with mana value X", where the
    /// target was chosen first, so X is its mana value.
    ///
    /// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
    GenericFor(&'static Amount),
    /// Pay one generic mana for each other matching card in the caster's graveyard. This
    /// belongs to the chosen spell cost ([CR 601.2f]): "plus all additional costs and cost
    /// increases, and minus all cost reductions."
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    ManaForOthersInGraveyard(&'static Filter),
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
    /// "Reveal your hand": every card in the hand of the player paying is shown to all players
    /// ([CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)). No card is chosen, and
    /// an empty hand pays it. Sasaya, Orochi Ascendant.
    RevealHand,
    /// "Get five poison counters": the player paying gets that many
    /// ([CR 122.1](https://yawgatog.com/resources/magic-rules/#R1221)): "A counter is a marker
    /// placed on an object or player". A player who can't get poison counters can't pay it.
    /// Only ward asks for it. The Serpent Society.
    GetPoison(u8),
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
    /// "Exile the top N cards of your library" as a cost, N at least 1. It can't be paid with fewer
    /// cards in the library ([CR 118.3]): "A player can't pay a cost without having the necessary
    /// resources to pay it fully." It moves cards from the library to a public zone, so it is paid
    /// after the other parts ([CR 601.2h]), and an ability with it is never a mana ability
    /// ([CR 605.1a]), as with [`CostPart::Mill`]. Arc-Slogger's "Exile the top ten cards of your
    /// library".
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    /// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    ExileTop(u8),
    /// "Exile the top N [kind of] cards of your graveyard": of the cards there that the filter
    /// accepts, the N put there last ([CR 404.2]), passing over the others. Nobody chooses them, and
    /// too few can't pay it (see CR 118.3). Alms, Necratog, Spinning Darkness.
    ///
    /// [CR 404.2]: https://yawgatog.com/resources/magic-rules/#R4042
    ExileTopOfGraveyard { count: u8, filter: Filter },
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
    /// it fully." A spell's additional cost, an activated ability's cost and ward
    /// ([`crate::Ability::ward`]) take it. It is paid after every other part.
    ///
    /// [CR 701.9b]: https://yawgatog.com/resources/magic-rules/#R7019b
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    DiscardAtRandom(u8),
    /// "As an additional cost to cast this spell, discard X cards at random": X is announced
    /// ([CR 107.3a]), no more than the other cards in the caster's hand, and that many are
    /// picked at random as [`Self::DiscardAtRandom`] picks them. Only a spell's additional
    /// cost takes it.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    DiscardAtRandomX,
    /// Done to the permanent whose static ability grants this ability, in an ability an
    /// Equipment gives the equipped creature: "Exile The Dominion Bracelet", "Tap Fishing
    /// Pole", "Sacrifice Deconstruction Hammer". The name refers only to that object ([CR 201.5a]): "the name refers only to the
    /// specific object which is that first ability's source." It can't be paid once that
    /// permanent has left the battlefield, grants the ability to another object instead or, for
    /// a tap, is tapped already ([CR 118.3]). A sacrifice also needs the payer to control that
    /// permanent ([CR 701.21a]): "A player can’t sacrifice something that isn’t a permanent, or
    /// something that’s a permanent they don’t control." Only [`CostAction::Exile`],
    /// [`CostAction::Tap`], [`CostAction::Sacrifice`] and [`CostAction::Unattach`] ("Unattach
    /// Toralf's Hammer", of an Equipment that is attached) are paid.
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    /// [CR 201.5a]: https://yawgatog.com/resources/magic-rules/#R2015a
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    Granter(CostAction),
    /// Choose an attached object matching this filter and unattach it as a cost.
    UnattachFromSource(&'static Filter),
    /// Mana equal to the mana cost of the card with the ability, as "The embalm cost is equal to its
    /// mana cost" ([`crate::Effect::GrantCardAbility`]). An {X} of it is 0 (see CR 107.3g). With no
    /// mana cost it can't be paid (see CR 118.6). [`Cost::mana`] is empty beside it.
    ItsManaCost,
    /// The mana cost of the card that the other part of this cost exiles from the payer's
    /// graveyard, as "Exile a creature card from your graveyard and pay its mana cost" says. The
    /// card is chosen as the activation begins, since the total cost needs its mana cost
    /// ([CR 601.2f]), and exiled as the cost is paid. An {X} of it is 0 (see CR 107.3g), and a card
    /// with no mana cost can't be chosen (see CR 118.6). [`Cost::mana`] is empty beside it. The
    /// effect names the card as [`Objects::Paid`]. Back from the Brink.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    PaidCardManaCost,
    /// Generic mana equal to an amount that the text works out, as "{X}" is where "X is the mana
    /// value of the exiled card" ([CR 107.3c]): "The controller of that spell or ability doesn’t
    /// get to choose the value." So the player who activates it announces no X, and the amount is
    /// added to the total cost ([CR 601.2f]). It is a cost of an activated ability alone: an effect
    /// that asks for such mana as it resolves says [`CostPart::GenericFor`]. Elite Arcanist.
    ///
    /// [CR 107.3c]: https://yawgatog.com/resources/magic-rules/#R1073c
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    GenericMana(&'static Amount),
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
    /// "Behold a [quality] and exile it": the one object is beheld as [`Self::Behold`] says, never
    /// the spell itself, and then that same object is exiled, all as the payment of one cost. The
    /// card is linked to the spell and to the permanent the spell becomes ([CR 607.2q]), whose
    /// ability names it as [`Objects::ExiledWithThis`]. A token can pay, and nothing refers to it
    /// afterwards. Only a spell's cost has it. Champions of the Perfect.
    ///
    /// [CR 607.2q]: https://yawgatog.com/resources/magic-rules/#R6072q
    BeholdAndExile(&'static Filter),
    /// "Behold three Elementals": `count` different objects, picked from the payer's hand and the
    /// permanents they control together ([`Self::Behold`]), none of them twice. The cards among
    /// them are revealed once the last is picked. With `choose_type` the payer names a creature
    /// type first, one that enough of them have, as "choose a creature type and behold two
    /// creatures of that type" says, and the spell keeps it ([`Filter::Chosen`]). Only a spell's
    /// cost has it. Kindle the Inner Flame and Celestial Reunion.
    BeholdMany {
        filter: &'static Filter,
        count: u8,
        choose_type: bool,
    },
    /// "−X", a loyalty ability's cost of X loyalty counters ([CR 107.7]): "Each activated
    /// ability of a planeswalker has a loyalty symbol in its cost." Its controller announces X
    /// (CR 107.3a), at most the loyalty counters there ([CR 118.3]): "A player can't pay a cost
    /// without having the necessary resources to pay it fully." Chandra, Flamecaller and Sorin,
    /// Vengeful Bloodlord.
    ///
    /// [CR 107.7]: https://yawgatog.com/resources/magic-rules/#R1077
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    LoyaltyX,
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
                CostPart::Loyalty(_) | CostPart::LoyaltyX => kinds::LOYALTY,
                CostPart::Chosen(..) | CostPart::Materials(_) | CostPart::Choose(_) => {
                    kinds::CHOSEN
                }
                CostPart::Life(_)
                | CostPart::LifeFor(_)
                | CostPart::LifeX
                | CostPart::GenericFor(_)
                | CostPart::ManaForOthersInGraveyard(_)
                | CostPart::PayCounters(..)
                | CostPart::PayCountersFor(..)
                | CostPart::PayCountersX(_)
                | CostPart::OneOf(_)
                | CostPart::Mill(_)
                | CostPart::ExileTop(_)
                | CostPart::ExileTopOfGraveyard { .. }
                | CostPart::DiscardAtRandom(_)
                | CostPart::DiscardAtRandomX
                | CostPart::SpendOnlyOnX(_)
                | CostPart::ItsManaCost
                | CostPart::OpponentGainsLife(_)
                | CostPart::EachOtherPlayerGainsLife(_)
                | CostPart::TargetOpponentDraws(_)
                | CostPart::PaidCardManaCost
                | CostPart::GenericMana(_)
                | CostPart::Granter(_)
                | CostPart::UnattachFromSource(_)
                | CostPart::RevealHand
                | CostPart::GetPoison(_)
                | CostPart::Behold(_)
                | CostPart::BeholdAndExile(_)
                | CostPart::BeholdMany { .. } => kinds::OTHER,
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

    /// The loyalty ability's cost "−X" ([`CostPart::LoyaltyX`]).
    pub const fn loyalty_x() -> Cost {
        Cost::of_parts(&[CostPart::LoyaltyX])
    }

    /// The power and alternate payment of [`crate::Ability::crew_or`].
    pub const fn crew_alternative(&self) -> Option<(u8, &'static Cost)> {
        let [CostPart::OneOf([crew, alternate])] = self.parts() else {
            return None;
        };
        let [
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    measure: Measure::TotalPower(n),
                    ..
                },
            ),
        ] = crew.parts()
        else {
            return None;
        };
        Some((*n, alternate))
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
            | CostAction::ExileAny
            | CostAction::Reveal
            | CostAction::RevealChoice
            | CostAction::RevealChosenOpponent
            | CostAction::RemoveCounter(_)
            | CostAction::RemoveCounters(..)
            | CostAction::RemoveCountersFromOne
            | CostAction::PutCounters(..)
            | CostAction::PutXCounters(_)
            | CostAction::Choose
            | CostAction::Exert
            | CostAction::Unattach
            | CostAction::Process
            | CostAction::PutExiledWithThis
            | CostAction::Bottom
            | CostAction::PutOnTop
            | CostAction::BeamUp { .. }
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

    /// Whether it is a loyalty ability's cost
    /// ([CR 606.1](https://yawgatog.com/resources/magic-rules/#R6061)).
    #[inline]
    pub const fn is_loyalty(&self) -> bool {
        self.kinds & kinds::LOYALTY != 0
    }

    /// Whether paying it taps, sacrifices or discards the object it is on: [`Cost::does`] of the
    /// three at once.
    #[inline]
    pub const fn taps_or_moves_itself(&self) -> bool {
        self.kinds & (kinds::TAP | kinds::SACRIFICE | kinds::DISCARD) != 0
    }

    /// Whether it may have a part whose payer chooses what pays it, which a choice of costs is too:
    /// [`Cost::chooses`] or [`Cost::pays_player_resources_or_chooses`].
    #[inline]
    pub const fn may_choose(&self) -> bool {
        self.kinds & (kinds::CHOSEN | kinds::OTHER) != 0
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

    /// Whether it sacrifices its source and any number of other permanents
    /// ([`CostPart::sacrifice_any_number_of_others`]), which go to the graveyard together.
    pub fn sacrifices_this_and_others(&self) -> bool {
        self.does(CostAction::Sacrifice)
            && (self.chosen_sacrifice())
                .is_some_and(|chosen| chosen.other && chosen.measure == Measure::AtLeast(0))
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
    /// of them), untap permanents they choose ([`CostPart::untap_n`]), or take counters from
    /// permanents they choose. That permanent may make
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
                    | CostAction::BeamUp { .. }
                    | CostAction::Untap
                    | CostAction::RemoveCounter(_)
                    | CostAction::RemoveCountersFromOne => true,
                    CostAction::Exile => self.chosen_exile().is_some(),
                    CostAction::Tap
                    | CostAction::Discard
                    | CostAction::Reveal
                    | CostAction::RevealChoice
                    | CostAction::RevealChosenOpponent
                    | CostAction::RemoveCounters(..)
                    | CostAction::PutCounters(..)
                    | CostAction::PutXCounters(_)
                    | CostAction::Choose
                    | CostAction::Exert
                    | CostAction::Unattach
                    | CostAction::Bottom
                    | CostAction::PutOnTop
                    | CostAction::Process
                    | CostAction::PutExiledWithThis
                    | CostAction::ExileAny => false,
                },
                CostPart::Materials(_) | CostPart::BeholdAndExile(_) => true,
                CostPart::OneOf(costs) => Self::some_moves_chosen(costs),
                CostPart::This(_)
                | CostPart::Loyalty(_)
                | CostPart::LoyaltyX
                | CostPart::Life(_)
                | CostPart::PayCounters(..)
                | CostPart::PayCountersFor(..)
                | CostPart::PayCountersX(_)
                | CostPart::DiscardHand
                | CostPart::RevealHand
                | CostPart::GetPoison(_)
                | CostPart::Mill(_)
                | CostPart::ExileTop(_)
                | CostPart::ExileTopOfGraveyard { .. }
                | CostPart::LifeFor(_)
                | CostPart::LifeX
                | CostPart::GenericFor(_)
                | CostPart::ManaForOthersInGraveyard(_)
                | CostPart::DiscardAtRandom(_)
                | CostPart::DiscardAtRandomX
                | CostPart::SpendOnlyOnX(_)
                | CostPart::ItsManaCost
                | CostPart::OpponentGainsLife(_)
                | CostPart::EachOtherPlayerGainsLife(_)
                | CostPart::TargetOpponentDraws(_)
                | CostPart::PaidCardManaCost
                | CostPart::GenericMana(_)
                | CostPart::Granter(_)
                | CostPart::UnattachFromSource(_)
                | CostPart::Choose(_)
                | CostPart::Behold(_)
                | CostPart::BeholdMany { .. } => false,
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

    /// Whether a part needs cards of the player's hand ([`CostPart::needs_hand_cards`]).
    pub fn takes_from_hand(&self) -> bool {
        self.parts.iter().any(CostPart::needs_hand_cards)
    }

    /// Whether paying it discards the hand of the player paying ([`CostPart::DiscardHand`]).
    #[inline]
    pub const fn discards_hand(&self) -> bool {
        self.kinds & kinds::HAND != 0
    }

    /// The loyalty counters it puts on or removes, if it is a loyalty ability's (CR 606.4) that
    /// says a number. None for "−X" ([`CostPart::LoyaltyX`]).
    #[inline]
    pub fn loyalty_change(&self) -> Option<i8> {
        if !self.is_loyalty() {
            return None;
        }
        self.parts.iter().find_map(|part| match part {
            CostPart::Loyalty(n) => Some(*n),
            CostPart::LoyaltyX
            | CostPart::This(_)
            | CostPart::Chosen(..)
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::ExileTopOfGraveyard { .. }
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. } => None,
        })
    }

    /// The measure of the objects its player chooses to pay it with, if it has such a part:
    /// of the first one. Crew keeps its printed power even with an alternate payment.
    #[inline]
    pub fn measure(&self) -> Option<Measure> {
        if !self.may_choose() {
            return None;
        }
        self.parts.iter().find_map(|part| match part {
            CostPart::Chosen(_, chosen) | CostPart::Materials(chosen) => Some(chosen.measure),
            CostPart::Choose(_) => Some(Measure::Count(1)),
            CostPart::OneOf(_) => self.crew_alternative().map(|(n, _)| Measure::TotalPower(n)),
            CostPart::This(_)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::ExileTopOfGraveyard { .. }
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. } => None,
        })
    }
}
