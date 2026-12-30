//! Where the cards an instruction looked at, revealed or found go: [`PutTo`], and the terms
//! that name it ([`Choose`] for a look, [`Revealed`] for a reveal-until).

use crate::characteristics::Types;
use crate::counter::CounterKind;
use crate::effect::{FaceDownWay, LibraryRest, Quality};
use crate::filter::{Filter, Stat};

/// Where chosen cards go. Onto the battlefield, they enter under the control of the player
/// who chose them ([CR 110.2a]): "If an effect instructs a player to put an object onto the
/// battlefield, that object enters the battlefield under that player's control unless the
/// effect states otherwise." Collected Company puts its creatures onto the battlefield,
/// Hermit Druid its basic land into the hand, and Cultivate one land onto the battlefield
/// tapped and the other into the hand.
///
/// [CR 110.2a]: https://yawgatog.com/resources/magic-rules/#R1102a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PutTo {
    /// "Into [their] hand", revealed first where `reveal` says so
    /// ([CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "To reveal a card,
    /// show that card to all players for a brief time."
    Hand { reveal: bool },
    /// "Onto the battlefield", tapped where `tapped` says so.
    Battlefield { tapped: bool },
    /// "Onto the battlefield. If it's a double-faced card, you may transform it": the card enters
    /// as it is, and then a card that can transform is offered the transform
    /// ([CR 701.27a]): "To transform a permanent, turn it over so that its other face is up."
    /// Only a look's [`Choose`] names it. Nick Fury, Agent of S.H.I.E.L.D.
    ///
    /// [CR 701.27a]: https://yawgatog.com/resources/magic-rules/#R70127a
    BattlefieldMayTransform,
    /// "Onto the battlefield with a shield counter on [it]": the counter is there as the card
    /// enters, not put on it afterwards
    /// ([CR 122.6a](https://yawgatog.com/resources/magic-rules/#R1226a)): "If an object enters
    /// the battlefield with counters on it, the effect causing the object to be given counters
    /// may specify which player puts those counters on it." Elspeth Resplendent.
    BattlefieldWithCounter(CounterKind),
    /// "Cloak [them]" or "manifest [them]": each card enters face down, a 2/2 that its controller
    /// may look at and turn face up ([`crate::Effect::Manifest`]), one at a time
    /// ([CR 701.58e](https://yawgatog.com/resources/magic-rules/#R70158e)): "those cards are
    /// cloaked one at a time." A card that a rule keeps off the battlefield stays where it is, so
    /// a look puts it with the rest. Only a look's [`Choose`] names it. Hide in Plain Sight. With
    /// [`FaceDownWay::ArtifactCreature5_5`] the cards enter together as that way says.
    BattlefieldFaceDown(FaceDownWay),
    /// "Into [their] graveyard".
    Graveyard,
    /// "Exile [them]", face up.
    Exile,
    /// "On the bottom of [their] library", one card. Only the second pick of a
    /// [`crate::Taken::ChooseThen`] names it: "Put one of them into your hand, put one of them on
    /// the bottom of your library, and exile one of them." Expressive Iteration.
    LibraryBottom,
    /// "You may put it onto the battlefield [if it's your turn]. If you don't put it onto
    /// the battlefield, put it into your hand." The card is offered for the battlefield only
    /// if it has one of the types in `only` (any card where `only` is none) and, with
    /// `your_turn`, only if it is its controller's turn as the instruction applies (see CR
    /// 608.2h); otherwise, or if it is declined or can't enter, it goes to its owner's hand.
    /// With `tapped` it enters tapped. Only a look's [`Choose`] of one card names it. The
    /// fields are small because every destination is held inside [`crate::Effect`].
    BattlefieldOrHand {
        tapped: bool,
        only: Types,
        your_turn: bool,
    },
    /// "If that card has mana value 2 or less, you may put it onto the battlefield and it
    /// gains haste until end of turn. If you didn't put the revealed card onto the
    /// battlefield this way, put it into your hand." Only a look offers the battlefield:
    /// a card of greater mana value, one kept back and one that can't enter go to the hand.
    /// With `haste`, a card that enters has haste until end of turn
    /// ([CR 702.10b](https://yawgatog.com/resources/magic-rules/#R70210b): "If a creature
    /// has haste, it can attack"). Break Out.
    BattlefieldOrHandIf { mana_value_at_most: i8, haste: bool },
    /// "You may put that card onto the battlefield if it's [filter]. Otherwise, put that card
    /// into your hand." The revealed card is offered for the battlefield only if it matches the
    /// filter; declining, a non-matching card, or an illegal entry (such as an Aura with no legal
    /// recipient) puts it into its owner's hand. An empty library does nothing. Matter Reshaper.
    MayEnterMatchingElseHand(&'static Filter),
    /// "If its mana value is less than or equal to the number of lands you control, put it onto the
    /// battlefield. Otherwise, put it into your hand." The card enters if it matches the filter,
    /// with nothing asked, and a card that doesn't goes to its owner's hand. The filter is read of
    /// the card where it was revealed, for the ability's controller, once the revealing is done
    /// ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of the
    /// spell or ability follows its instructions in the order written." Only the card found by an
    /// [`crate::Effect::RevealUntil`] has it. Part in Friendship.
    BattlefieldIfElseHand(&'static Filter),
    /// "Put all nonland cards chosen this way onto the battlefield, then put all land cards
    /// chosen this way onto the battlefield tapped": two moves in that order
    /// ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of the
    /// spell or ability follows its instructions in the order written." Only a look's [`Choose`]
    /// names it. Hew the Entwood.
    BattlefieldLandsTapped,
    /// "You may reveal up to two creature and/or land cards from among them, then put the rest on
    /// the bottom of your library in a random order. Put all land cards revealed this way onto the
    /// battlefield tapped and put all creature cards revealed this way into your hand": the chosen
    /// cards are revealed, the rest leave, and then the lands enter before the others go to the hand
    /// ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of the
    /// spell or ability follows its instructions in the order written." A land creature card enters,
    /// and is a new object when the others move (see CR 400.7). Only a look's [`Choose`] of "up to"
    /// some cards names it. Zimone's Experiment.
    LandsTappedElseHand,
    /// "Onto the battlefield under your control", of cards another player revealed
    /// ([CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)): "that object enters
    /// the battlefield under that player's control unless the effect states otherwise." Only the
    /// card found by an [`crate::Effect::RevealUntil`] has it. Sméagol, Helpful Guide.
    BattlefieldUnderYours { tapped: bool },
    /// "Onto the battlefield tapped and attacking" ([CR 508.4]): "its controller chooses which
    /// defending player, planeswalker a defending player controls, or battle a defending player
    /// protects it's attacking as it enters the battlefield". It enters under the control of the
    /// player who revealed it, and only the card found by an [`crate::Effect::RevealUntil`] has
    /// it. Raph & Mikey, Troublemakers.
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    BattlefieldAttacking,
    /// "Put that card onto the battlefield attached to that creature". An Equipment that can't
    /// be attached to it, or with the creature gone, enters unattached
    /// ([CR 301.5e](https://yawgatog.com/resources/magic-rules/#R3015e)); an Aura stays where it
    /// is (see CR 303.4i). Only the card found by an [`crate::Effect::RevealUntil`] has it.
    /// Rohirrim Chargers.
    BattlefieldAttachedTo(&'static crate::Objects),
    /// "You may cast that card without paying its mana cost. Put all revealed cards not cast
    /// this way on the bottom of your library in a random order"
    /// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)). The card found by an
    /// [`crate::Effect::RevealUntil`] is offered, and if it isn't cast it goes with the rest.
    /// Only that instruction has it. Plargg, Dean of Chaos.
    CastFreeOrBottom,
    /// "Reveal [selected cards], then put [them] on top of your library in any order": only
    /// the chosen cards are revealed to all players
    /// ([CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a): "To reveal a card,
    /// show that card to all players for a brief time."), then the chooser orders them on top
    /// of the library privately (see CR 401.4). Only a look's [`Choose`] names it, with the
    /// remaining cards ordered on the bottom. Fertile Thicket, Munda, Ambush Leader.
    RevealOnTop,
}

/// "Put [up to] [count] [filter] cards from among them [to]", of the cards an
/// [`crate::Effect::Dig`] looks at ([`crate::Taken::Choose`]). `count == u8::MAX` is "any
/// number of". Without `up_to`, the player takes `count` cards the filter accepts, or all of
/// them if there are fewer. Collected Company's "Put up to two creature cards with mana value
/// 3 or less from among them onto the battlefield", Stock Up's "Put two of them into your
/// hand" and Once Upon a Time's "You may reveal a creature or land card from among them and
/// put it into your hand".
#[derive(Clone, Copy, Debug)]
pub struct Choose {
    pub count: u8,
    pub up_to: bool,
    pub filter: Filter,
    pub to: PutTo,
    /// "With different [powers]": no two of the cards taken may have the same value of this
    /// quality, as [`crate::TargetSpec::different`] says of targets. A card that has the value
    /// of a card already chosen can't be chosen. A creature card and a Vehicle card each have
    /// a power, and a "*" is what its characteristic-defining ability says in the library
    /// ([CR 604.3](https://yawgatog.com/resources/magic-rules/#R6043)): "Characteristic-defining
    /// abilities function in all zones." Only a choice of "up to" or "any number of" has it.
    pub different: Option<Quality>,
}

/// "Put any number of [filter] cards with total mana value [total] or less from among them
/// [to]", of the cards an [`crate::Effect::Dig`] looks at ([`crate::Taken::ChooseTotal`]). The
/// player picks them one at a time, and only a card that still fits beside those picked is
/// offered, as [`crate::PickLimit::UpToTotal`] does of other choices (see CR 608.2d). The cards
/// picked go there together. Ao, the Dawn Sky.
#[derive(Clone, Copy, Debug)]
pub struct ChooseTotal {
    pub filter: Filter,
    pub to: PutTo,
    pub stat: Stat,
    pub total: u8,
}

impl PutTo {
    /// How the cards are turned face down, if they enter so.
    pub const fn face_down(self) -> Option<FaceDownWay> {
        if let PutTo::BattlefieldFaceDown(way) = self {
            Some(way)
        } else {
            None
        }
    }
}

impl Choose {
    /// "Put [count] of them into your hand", without revealing them: the take of Stock Up,
    /// Telling Time and A Little Chat.
    pub const fn into_hand(count: u8) -> Choose {
        Choose {
            count,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
            different: None,
        }
    }

    /// "You may reveal a [filter] card from among them and put it into your hand": one card
    /// the filter accepts, or none, as Once Upon a Time and Narset, Parter of Veils take.
    pub const fn may_reveal_into_hand(filter: Filter) -> Choose {
        Choose {
            count: 1,
            up_to: true,
            filter,
            to: PutTo::Hand { reveal: true },
            different: None,
        }
    }

    /// Whether this is [`Choose::into_hand`] of some count: any cards, not revealed, all that
    /// it names.
    pub const fn is_into_hand(&self) -> bool {
        !self.up_to
            && matches!(self.filter, Filter::Any)
            && matches!(self.to, PutTo::Hand { reveal: false })
    }

    /// Whether this is [`Choose::may_reveal_into_hand`] of some filter.
    pub const fn is_may_reveal_into_hand(&self) -> bool {
        self.count == 1 && self.up_to && matches!(self.to, PutTo::Hand { reveal: true })
    }
}

/// What happens to the cards an [`crate::Effect::RevealUntil`] revealed: the card that matched
/// goes to `found`, and the others to `rest`. Hermit Druid's "Put that card into your hand and
/// all other cards revealed this way into your graveyard", and Abundant Harvest's "Put that
/// card into your hand and the rest on the bottom of your library in a random order".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Revealed {
    pub found: PutTo,
    pub rest: LibraryRest,
    /// How many cards the filter must accept before the revealing stops, 1 unless the card
    /// says more: "until you reveal two land cards" (Skyserpent Seeker). Every one accepted
    /// goes to `found`, at once ([CR 101.4]): "Then the actions happen simultaneously."
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    pub matches: u8,
}

impl Revealed {
    /// Stops at the first card the filter accepts.
    pub const fn new(found: PutTo, rest: LibraryRest) -> Revealed {
        Revealed {
            found,
            rest,
            matches: 1,
        }
    }

    /// The filter that says where the card found goes, if one does
    /// ([`PutTo::BattlefieldIfElseHand`]).
    #[must_use]
    pub const fn sorting(&self) -> Option<&'static Filter> {
        if let PutTo::BattlefieldIfElseHand(filter) = self.found {
            Some(filter)
        } else {
            None
        }
    }

    /// [`Revealed::sorting`] of what an [`crate::Effect::RevealUntil`] does with its cards, if it
    /// moves them.
    pub(crate) const fn sorts(then: Option<&Revealed>) -> Option<&'static Filter> {
        match then {
            Some(then) => then.sorting(),
            None => None,
        }
    }

    /// The same, but stops at the `matches`th card the filter accepts.
    #[must_use]
    pub const fn matching(self, matches: u8) -> Revealed {
        Revealed { matches, ..self }
    }
}

/// [`Choose::into_hand`] of every count, so that [`crate::taken_into_hand`] can name one for
/// a count known only as the instruction resolves.
pub(crate) static INTO_HAND: [Choose; 256] = {
    let mut all = [Choose::into_hand(0); 256];
    let mut n: u8 = 0;
    loop {
        all[n as usize] = Choose::into_hand(n);
        if n == u8::MAX {
            break;
        }
        n += 1;
    }
    all
};
