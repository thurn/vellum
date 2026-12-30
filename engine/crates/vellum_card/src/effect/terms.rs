//! The parameters an entry has of its own: where, in what order and on what terms.

use crate::characteristics::Types;
use crate::characteristics::{Colors, Supertypes};
use crate::continuous::Modification;
use crate::counter::CounterKind;
use crate::effect::{Amount, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::mana::ManaCost;
use crate::words::ColorWords;

mod any_color;
mod arrival;
mod attacking;
mod copy_change;
mod costs;
mod instead;
mod library;
mod permit;
mod prevention;
mod put;
mod substitute;
mod tokens;

pub use costs::Lowers;

pub use arrival::Arrival;
pub use library::{LibraryOrder, LibraryRest};
pub use permit::PermitStatus;
pub use prevention::{Follow, PreventSide, Prevention};

pub use copy_change::CopyChange;

pub use attacking::{Attacking, Defenders};
pub(crate) use put::INTO_HAND;
pub use put::{Choose, ChooseTotal, PutTo, Revealed};
pub use substitute::CastSubstitute;
pub use tokens::{CounteredTokens, SizedTokens};

/// Whether it is day or night, or neither ([CR 732.1]): "Day and night are designations that
/// the game itself can have. The game starts with neither designation." Read by
/// [`Condition::ItIs`] and set by [`Effect::ItBecomes`]: The Celestus's "If it's night, it
/// becomes day. Otherwise, it becomes night." and Brimstone Vandal's "If it's neither day nor
/// night, it becomes day as this creature enters." The vocabulary's twin of the kernel's
/// `DayNight`, which this crate does not depend on.
///
/// [CR 732.1]: https://yawgatog.com/resources/magic-rules/#R7321
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TimeOfDay {
    Neither,
    Day,
    Night,
}

/// What stops an [`Effect::ExileUntil`] instruction, which exiles cards one at a time from the top
/// of the player's library until it has exiled a card that satisfies this, or the library is empty.
/// If a card matched, it runs its `when_found` with that card as [`Objects::Those`]. Its outcome is
/// those of the cards that are still in exile.
#[derive(Clone, Copy, Debug)]
pub enum ExileMatch {
    /// Stop at a card accepted by `filter`: "until you exile a nonland card". With `below`, its
    /// mana value must also be less than that amount (see CR 702.85a).
    Card {
        filter: Filter,
        below: Option<Amount>,
    },
    /// Stop once `count` cards accepted by `filter` are exiled: "until you exile X permanent
    /// cards". `count` is read once, before anything is exiled, and with none wanted nothing is.
    /// `when_found` runs with every such card as [`Objects::Those`], also when the library ran out
    /// first. Auspicious Starrix.
    Cards { filter: Filter, count: Amount },
    /// Exile the spell that caused the cast trigger first, if it is still on the stack.
    /// Stop at a card sharing at least one card type with that spell, using its last known
    /// types if it already left the stack. The original spell joins the instruction's outcome
    /// if still in exile.
    SharesTypeWithTriggeringSpell,
    /// Stop once the cards exiled have this total mana value or more: "until that player has exiled
    /// cards with total mana value 20 or greater". The last of them is the card that matched.
    TotalManaValue(u8),
}

/// What ends an [`Effect::Repeat`] after each pass of its process. A pass that brings a player to 0
/// life does not end the loop: they lose as a state-based action after resolution.
#[derive(Clone, Copy, Debug)]
pub enum Stop {
    /// "You may repeat this process any number of times": before each further pass the
    /// player is asked ([`crate::Purpose::Repeat`]), and the loop ends when they decline.
    PlayerChooses,
    /// "If [condition], repeat this process": the condition is read after each pass, with
    /// [`Objects::Those`] and [`Condition::Did`] reading what the pass did, and the loop ends
    /// unless it holds.
    Unless(&'static Condition),
    /// "If [condition], [then] and repeat this process." The action's outcome does not
    /// decide whether the process repeats.
    UnlessThen {
        condition: &'static Condition,
        then: &'static Effect,
    },
    /// "[Do something] X times": the amount is read once, before the first pass, and with an
    /// amount of 0 there is no pass at all. [`Objects::Those`] after it is what every pass
    /// acted on, as "each of those creatures" of Valgavoth's Onslaught names them.
    Times(&'static Amount),
}

impl Stop {
    /// The condition checked after a pass, if the repeat does not ask a player.
    pub const fn condition(self) -> Option<&'static Condition> {
        match self {
            Self::PlayerChooses | Self::Times(_) => None,
            Self::Unless(condition) | Self::UnlessThen { condition, .. } => Some(condition),
        }
    }

    /// The instruction carried out after the condition holds and before the next pass.
    pub const fn action(self) -> Option<&'static Effect> {
        match self {
            Self::UnlessThen { then, .. } => Some(then),
            Self::PlayerChooses | Self::Unless(_) | Self::Times(_) => None,
        }
    }

    /// How many passes there are, if that is set before the first.
    pub const fn times(self) -> Option<&'static Amount> {
        match self {
            Self::Times(amount) => Some(amount),
            Self::PlayerChooses | Self::Unless(_) | Self::UnlessThen { .. } => None,
        }
    }
}

/// Where in a library a card is put.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LibraryPosition {
    /// "On top of".
    Top,
    /// "On the bottom of".
    Bottom,
    /// "On the bottom of, in a random order".
    BottomRandom,
    /// "On their choice of the top or bottom of": each card's owner chooses as the
    /// instruction is reached (CR 608.2d).
    TopOrBottom,
    /// "Nth from the top or on the bottom", as Lost Days' "second from the top or on the
    /// bottom": each card's owner chooses as the instruction is reached (CR 608.2d). A library
    /// too short for the first place takes the card on its bottom, as [`Self::FromTop`] does.
    FromTopOrBottom(u8),
    /// "Nth from the top", the top card being first
    /// ([CR 401.7](https://yawgatog.com/resources/magic-rules/#R4017)): "If an effect causes
    /// a player to put a card into a library 'Nth from the top,' and that library has fewer
    /// than N cards in it, the player puts that card on the bottom of that library."
    FromTop(u8),
    /// "Just beneath the top X cards of" the library, the count read as the instruction applies
    /// (see [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)). A library with
    /// fewer cards takes the card on its bottom (see CR 401.7). Quarry Colossus.
    Below(&'static Amount),
    /// "On top of, in any order": each owner arranges their own cards, in turn order
    /// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two
    /// or more cards in a specific position in a library at the same time, the owner of those
    /// cards may arrange them in any order." As Doomsday puts the chosen cards back.
    TopAnyOrder,
    /// "On top of", with each owner arranging their own cards under CR 401.4,
    /// as Plow Under puts the targeted lands back.
    TopOwnerOrder,
    /// [`LibraryPosition::TopAnyOrder`] where the player who controls the spell or ability
    /// orders another player's cards, as Agonizing Memories does.
    TopAnyOrderByController,
    /// "On the bottom of", with each owner arranging their own cards in turn order (CR 401.4),
    /// as Terminus and Hallowed Burial put all creatures there.
    BottomAnyOrder,
}

/// What a permission to cast says of a spell cast by it ([`Effect::PermitCast`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate phrase of the permission's Oracle text"
)]
pub struct CastTerms {
    /// "A spell cast this way costs {N} more to cast": a cost increase
    /// ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f)): the total cost is
    /// the mana cost "plus all additional costs and cost increases". Generic mana.
    pub costs_more: u8,
    /// "If that spell doesn't target a creature you control, it costs {N} more to cast this way":
    /// what takes the increase of `costs_more` off again, a
    /// [`Governed::SpellCosts`](crate::Governed) that lowers the cost by as much for the spells
    /// that target such a creature ([`Filter::Targets`]). Only the spell cast under the permission
    /// reads it, with its caster as "you", once its targets are chosen (see CR 601.2f). Made with
    /// [`CastTerms::costing_more_unless`]. Mavinda, Students' Advocate.
    pub costs_more_unless: Option<Lowers>,
    /// "It costs {N} less to cast this way": a cost reduction ([`CastTerms::costing_less`]).
    pub costs_less: u8,
    /// "Each land played this way enters tapped": a land played under the permission enters
    /// tapped ([CR 614.1c](https://yawgatog.com/resources/magic-rules/#R6141c)): "Effects
    /// that read ... are replacement effects."
    pub lands_tapped: bool,
    /// "If you do, it enters tapped": a land played under the permission enters tapped, and so
    /// does the permanent that a spell cast under it becomes
    /// ([`CastTerms::permanents_entering_tapped`]).
    pub permanents_tapped: bool,
    /// "If that spell would be put into your graveyard, exile it instead": a replacement effect on
    /// the spell ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that
    /// use the word 'instead' are replacement effects."
    pub exiled_instead: bool,
    /// "If an instant or sorcery spell cast this way would be put into your graveyard, exile it
    /// instead": `exiled_instead` for the spells this accepts alone, read of the face cast. Another
    /// spell cast on these terms goes where it would. Made with
    /// [`CastTerms::exiled_instead_if`]. Bilbo, Thief in the Night.
    pub exiled_if: Option<&'static Filter>,
    /// "If that spell would be put into a graveyard, put it on the bottom of its owner's library
    /// instead": another replacement effect on the spell (see CR 614.1a), never with
    /// `exiled_instead`. Kylox's Voltstrider.
    pub bottomed_instead: bool,
    /// "May play it" rather than "may cast it" ([CR
    /// 701.18b](https://yawgatog.com/resources/magic-rules/#R70118b)): "To play a card means to
    /// play that card as a land or to cast that card as a spell, whichever is appropriate." For a
    /// nonland card the two are the same. A land card may be played under it, which uses one of the
    /// player's land plays and only at the time they could play a land from their hand.
    pub played: bool,
    /// "On a later turn": the permission starts after the turn that granted it ends.
    pub later_turns: bool,
    /// "Without paying its mana cost", as Mind's Desire and Urza, Lord High Artificer let the
    /// exiled card be played: an alternative cost
    /// ([CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)), so the face's own
    /// alternative costs can't be chosen with it, and X is zero.
    pub free: bool,
    /// "By paying [cost] rather than its mana cost", as airbend lets the exiled card be cast
    /// for {2}: an alternative cost ([CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)),
    /// so the face's own alternative costs can't be chosen with it, and X is zero. Never with
    /// `free`, and of generic mana alone, the one kind of cost a casting permission keeps (the
    /// definition check refuses both).
    pub instead: Option<ManaCost>,
    /// "By paying an amount of {E} equal to its mana value rather than paying its mana cost", as
    /// Amped Raptor says of the card it exiled: that many counters of this kind, an alternative
    /// cost ([CR 118.9]): "An alternative cost is a cost listed in a spell's text, or applied to it
    /// from another effect, that its controller may pay rather than paying the spell's mana cost."
    /// The mana value is that of the face cast, with X as 0 (see CR 107.3b). Said only of a cast
    /// offered as an effect resolves ([`Effect::MayCast`]), and never with `free`.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    pub counters_for_mana_value: Option<CounterKind>,
    /// "By waterbending {X} rather than paying its mana cost, where X is its mana value", as
    /// Hama, the Bloodbender says of the card exiled: an alternative cost of generic mana, as
    /// `instead` is, equal to the card's mana value as the permission starts, each of which may be
    /// paid by tapping an artifact or creature ([CR 701.67a]): "“Waterbend [cost]” means “Pay
    /// [cost]. For each generic mana in that cost, you may tap an untapped artifact or creature
    /// you control rather than pay that mana.”" Never with `free` or `instead`.
    ///
    /// [CR 701.67a]: https://yawgatog.com/resources/magic-rules/#R70167a
    pub waterbends_mana_value: bool,
    /// "During your turn": the player may cast the card only while they are the active player
    /// ([CR 102.1]): "The active player is the player whose turn it is." The card's own timing
    /// rules apply as well.
    ///
    /// [CR 102.1]: https://yawgatog.com/resources/magic-rules/#R1021
    pub during_your_turn: bool,
    /// "Mana of any type can be spent to cast spells this way": every colored, hybrid and colorless
    /// symbol of the cost, {C} included, can be paid with one mana of any type ([CR 609.4b]): "If
    /// an effect allows a player to spend mana “as though it were mana of any [type or color],”
    /// this affects only how the player may pay a cost." Black Cat, Cunning Thief.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    pub any_mana: bool,
    /// "You may spend colorless mana as though it were mana of any color to cast that spell":
    /// each colored, hybrid and Phyrexian symbol of the cost can be paid with one colorless mana
    /// too, and mana of each color pays only what it could ([CR 609.4b]): "this affects only how
    /// the player may pay a cost. It doesn't change that cost, and it doesn't change what mana was
    /// actually spent to pay that cost." Abstruse Appropriation.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    pub colorless_any_color: bool,
    /// "You may spend mana as though it were mana of any color to cast that spell": each colored
    /// and hybrid symbol of the cost can be paid with one mana of any type, while `{C}` still asks
    /// for colorless mana (see CR 107.4c). Curse of Hospitality.
    pub any_color: bool,
    /// "Pay life equal to its mana value" ([`CastTerms::pay_life_mana_value`]).
    pub pay_life_mana_value: bool,
    /// Whether the card is plotted, foretold or warped while the permission lasts, as plot,
    /// foretell and warp make it ([`PermitStatus`]).
    pub status: PermitStatus,
    /// Worded "you may play that card this turn", as cards printed since 2021 say, rather than
    /// "until end of turn, you may play that card": the same permission, read only by the renderer.
    pub worded_this_turn: bool,
    /// "You may play it if you control a Kavu": read for the player each time the card is
    /// offered, and not again once they have begun to cast it
    /// ([CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows that
    /// player to cast it". Without it the card stays where it is, permitted and unusable.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    pub only_if: Option<&'static Condition>,
    /// "You may cast a permanent spell": the kind of spell an offer lets the card be cast as.
    /// It is read of each face that could be cast, not of the card, since the card being cast
    /// determines the spell's characteristics
    /// ([CR 601.3e](https://yawgatog.com/resources/magic-rules/#R6013e)). So a creature card
    /// with an instant face offers that face as an instant spell and not as a permanent one.
    /// A lasting permission says it only of instant and sorcery spells
    /// ([`CastTerms::of_instants_and_sorceries`]): "You may cast instant and sorcery spells from
    /// among them this turn", of creature spells ([`CastTerms::of_creatures`]), and of spells
    /// with exactly three colors ([`CastTerms::of_three_colors`]) or of one color
    /// ([`CastTerms::of_one_color`]).
    pub spell: Option<&'static Filter>,
    /// "As an Adventure": the card may be cast only as its Adventure ([CR 716.3]): "As a player
    /// plays an adventurer card, the player chooses whether they play the card normally or as an
    /// Adventure." A card without one may not be cast at all. Said only of a permission that lasts.
    /// Mosswood Dreadknight.
    ///
    /// [CR 716.3]: https://yawgatog.com/resources/magic-rules/#R7163
    pub adventure_only: bool,
    /// "You may play one of those cards": the most spells cast and lands played under the permissions
    /// one instruction gives, over all its cards ([`CastTerms::once`], [`CastTerms::up_to`]).
    pub max_casts: Option<u8>,
    /// "If you do, it has affinity for artifacts" ([`CastTerms::with_affinity`]).
    pub affinity: Option<Lowers>,
    /// "If able": the player can't decline ([`crate::effect::build::cast_if_able_free`]).
    pub mandatory: bool,
}

impl CastTerms {
    /// A permission that says nothing more of the spell.
    pub const PLAIN: CastTerms = CastTerms {
        costs_more: 0,
        costs_more_unless: None,
        costs_less: 0,
        lands_tapped: false,
        permanents_tapped: false,
        exiled_instead: false,
        exiled_if: None,
        bottomed_instead: false,
        played: false,
        later_turns: false,
        free: false,
        counters_for_mana_value: None,
        instead: None,
        waterbends_mana_value: false,
        during_your_turn: false,
        any_mana: false,
        any_color: false,
        colorless_any_color: false,
        pay_life_mana_value: false,
        status: PermitStatus::None,
        worded_this_turn: false,
        only_if: None,
        spell: None,
        adventure_only: false,
        max_casts: None,
        affinity: None,
        mandatory: false,
    };

    /// "Without paying its mana cost", and nothing more.
    pub const FREE: CastTerms = CastTerms::PLAIN.free();

    /// A plotted card's permission: on a later turn, without paying its mana cost (see
    /// CR 702.170d).
    pub const PLOTTED: CastTerms = CastTerms {
        later_turns: true,
        free: true,
        status: PermitStatus::Plotted,
        ..CastTerms::PLAIN
    };

    /// A foretold card's permission: on a later turn, for its foretell cost (see CR 702.143a).
    pub const FORETOLD: CastTerms = CastTerms {
        later_turns: true,
        status: PermitStatus::Foretold,
        ..CastTerms::PLAIN
    };

    /// A warped card's permission: on a later turn, for its own costs (see CR 702.185a).
    pub const WARPED: CastTerms = CastTerms {
        later_turns: true,
        status: PermitStatus::Warped,
        ..CastTerms::PLAIN
    };

    /// An airbent card's permission: by paying {2} rather than its mana cost (see CR 701.65a).
    pub const AIRBENT: CastTerms = CastTerms {
        instead: Some(ManaCost::generic(2)),
        ..CastTerms::PLAIN
    };

    /// These terms, with "if [condition]" ([`CastTerms::only_if`]).
    #[must_use]
    pub const fn only_if(self, condition: &'static Condition) -> CastTerms {
        CastTerms {
            only_if: Some(condition),
            ..self
        }
    }

    /// These terms, with "on a later turn".
    #[must_use]
    pub const fn from_later_turns(self) -> CastTerms {
        CastTerms {
            later_turns: true,
            ..self
        }
    }

    /// These terms, with "during your turn".
    #[must_use]
    pub const fn during_your_turn(self) -> CastTerms {
        CastTerms {
            during_your_turn: true,
            ..self
        }
    }

    /// These terms, with "if you do, it enters tapped" of a permanent card, whether it is played
    /// as a land or cast as a permanent spell
    /// ([CR 614.1c](https://yawgatog.com/resources/magic-rules/#R6141c)): "Effects that read
    /// ... are replacement effects." Said only with [`CastTerms::played`].
    #[must_use]
    pub const fn permanents_entering_tapped(self) -> CastTerms {
        CastTerms {
            permanents_tapped: true,
            ..self
        }
    }

    /// These terms, with "each land played this way enters tapped".
    #[must_use]
    pub const fn lands_entering_tapped(self) -> CastTerms {
        CastTerms {
            lands_tapped: true,
            ..self
        }
    }

    /// These terms, worded "may play it" (CR 701.18b).
    #[must_use]
    pub const fn played(self) -> CastTerms {
        CastTerms {
            played: true,
            ..self
        }
    }

    /// These terms, with "you may spend colorless mana as though it were mana of any color to cast
    /// that spell".
    #[must_use]
    pub const fn colorless_any_color(self) -> CastTerms {
        CastTerms {
            colorless_any_color: true,
            ..self
        }
    }

    /// These terms, with "mana of any type can be spent to cast spells this way".
    #[must_use]
    pub const fn any_mana(self) -> CastTerms {
        CastTerms {
            any_mana: true,
            ..self
        }
    }

    /// These terms, worded "this turn" after the card rather than "until end of turn" before
    /// it, as Zuko, Exiled Prince and Caves of Chaos Adventurer say "you may play that card
    /// this turn".
    #[must_use]
    pub const fn worded_this_turn(self) -> CastTerms {
        CastTerms {
            worded_this_turn: true,
            ..self
        }
    }

    /// These terms, with "without paying its mana cost" (CR 118.9).
    #[must_use]
    pub const fn free(self) -> CastTerms {
        CastTerms { free: true, ..self }
    }

    /// Whether they are for spells with exactly three colors, a kind of spell that a permission
    /// that lasts can keep ([`CastTerms::spell`]).
    #[must_use]
    pub const fn of_three_colors(&self) -> bool {
        matches!(self.spell, Some(Filter::ColorCount(3)))
    }

    /// Whether they are for instant and sorcery spells, a kind of spell that a permission
    /// that lasts can keep ([`CastTerms::spell`]).
    #[must_use]
    pub const fn of_instants_and_sorceries(&self) -> bool {
        const BOTH: Types = Types::INSTANT.union(Types::SORCERY);
        matches!(self.spell, Some(Filter::Types(types))
            if types.minus(BOTH).is_empty() && BOTH.minus(*types).is_empty())
    }

    /// These terms, with "cast a [kind] spell" ([`CastTerms::spell`]).
    #[must_use]
    pub const fn spells(self, kind: &'static Filter) -> CastTerms {
        CastTerms {
            spell: Some(kind),
            ..self
        }
    }

    /// These terms, with "as an Adventure" ([`CastTerms::adventure_only`]).
    #[must_use]
    pub const fn as_an_adventure(self) -> CastTerms {
        CastTerms {
            adventure_only: true,
            ..self
        }
    }
}

/// Which way up a resolution's offer casts a card ([`Effect::MayCast`]).
///
/// [`Effect::MayCast`]: crate::Effect::MayCast
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CastFace {
    /// As one of the faces its caster may choose.
    Up,
    /// "Face down as a 2/2 creature spell", which has "no text, no name, no subtypes, and no
    /// mana cost" ([CR 708.2a](https://yawgatog.com/resources/magic-rules/#R7082a)), whatever
    /// card it is. The permanent it becomes has a replacement effect of its own, which
    /// outlasts what made the offer: "if the creature that spell becomes as it resolves has
    /// not been turned face up and would assign or deal damage, be dealt damage, or become
    /// tapped, instead it's turned face up and assigns or deals damage, is dealt damage, or
    /// becomes tapped".
    DownTurnedUpWhenUsed,
    /// "Play it" ([CR 701.18b](https://yawgatog.com/resources/magic-rules/#R70118b)): "To play
    /// a card means to play that card as a land or to cast that card as a spell, whichever is
    /// appropriate." A spell is cast as with [`CastFace::Up`]. A land is played: it uses one of
    /// the player's land plays, and only during their own turn
    /// ([CR 305.3](https://yawgatog.com/resources/magic-rules/#R3053)): "A player can't play a
    /// land, for any reason, if it isn't their turn." Shelldock Isle's and Mosswort Bridge's
    /// "you may play the exiled card without paying its mana cost", and Windbrisk Heights'.
    Played,
    /// "Cast it transformed": its back face is up on the stack
    /// ([CR 712.8a](https://yawgatog.com/resources/magic-rules/#R7128a)): "If a double-faced
    /// card or a copy of a double-faced card is cast as a spell “transformed” or “converted,”
    /// it's put on the stack with its back face up." Only that face is evaluated to see
    /// whether it can be cast (see CR 712.8c), and a card with no transforming back face can't
    /// be cast this way. Every Siege's intrinsic ability ([`crate::Ability::siege`]) casts its
    /// card so, as Invasion of Zendikar's and Invasion of Gobakhan's do.
    Transformed,
}

/// How a copy differs from what it copies
/// ([CR 707.9](https://yawgatog.com/resources/magic-rules/#R7079)): "Copy effects may include
/// modifications or exceptions to the copying process." Its changes, applied in order, set
/// values that become part of the copy's copiable values
/// ([CR 707.9b](https://yawgatog.com/resources/magic-rules/#R7079b)): "Some copy effects
/// modify a characteristic as part of the copying process. The final set of values for that
/// characteristic becomes part of the copiable values of the copy." A face lists its
/// exceptions ([`crate::Face::excepts`]), and an effect names one by its index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CopyException(pub &'static [CopyChange]);

impl CopyException {
    /// "Except it's 1/1", as offspring's copy is made
    /// ([CR 702.175a](https://yawgatog.com/resources/magic-rules/#R702175a)): "create a token
    /// that's a copy of it, except it's 1/1."
    pub const ONE_ONE: CopyException = CopyException(&[CopyChange::PowerToughness(1, 1)]);

    /// "Except that the copy is red", as Fork copies a spell.
    pub const RED: CopyException =
        CopyException(&[CopyChange::Colors(ColorWords::new(Colors::RED))]);

    /// "Except it isn't legendary if the spell is legendary", as Double Major copies a
    /// creature spell.
    pub const NOT_LEGENDARY: CopyException =
        CopyException(&[CopyChange::WithoutSupertypes(Supertypes::LEGENDARY)]);

    /// "Except it's legendary", as Adagia, Windswept Bastion copies a permanent.
    pub const LEGENDARY: CopyException =
        CopyException(&[CopyChange::WithSupertypes(Supertypes::LEGENDARY)]);
}

/// Which of the cards a player looks at they take into their hand ([`Effect::Dig`]).
#[derive(Clone, Copy, Debug)]
pub enum Taken {
    /// Take none into your hand.
    None,
    /// "Put [up to] [n] [filter] cards from among them [somewhere]": that many cards the
    /// filter accepts, of the player's choice, or all of them if there are no more (CR 609.3),
    /// moved together. See [`Choose`].
    Choose(&'static Choose),
    /// [`Taken::Choose`] of at most `amount` cards, not of its count (see CR 107.3a).
    ChooseAmount(&'static Choose, &'static Amount),
    /// "Reveal the top [n] cards of your library. You may put any number of [filter] cards from
    /// among them [somewhere]": a [`Taken::Choose`] of cards that every player is shown first
    /// ([CR 701.20a]): "To reveal a card, show that card to all players for a brief time." The
    /// rest are all the cards still in the library, with a card chosen that could not enter the
    /// battlefield, such as an Aura with nothing to enchant.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    ChooseRevealed(&'static Choose),
    /// [`Taken::ChooseRevealed`] under a total mana value of `budget` or less, limiting the count too.
    ChooseRevealedTotal {
        choice: &'static Choose,
        budget: &'static Amount,
    },
    /// "From among those cards", of the ones the effect looked at with an earlier
    /// [`Effect::LookAt`] and not of the top of the library again, `look` of them: Birthing
    /// Ritual's "Look at the top seven cards of your library. Then you may sacrifice a creature.
    /// If you do, you may put a creature card ... from among those cards onto the battlefield".
    /// Where the sacrifice shuffled the library, as Darksteel Colossus's does, those cards are
    /// new objects the effect can't find ([CR 701.20d]): "If cards in a player's library are
    /// shuffled or otherwise reordered, any revealed cards that are reordered stop being revealed
    /// and become new objects." So it takes none, and there is no rest.
    ///
    /// [CR 701.20d]: https://yawgatog.com/resources/magic-rules/#R70120d
    ChooseLooked(&'static Choose),
    /// [`Taken::Choose`] of the first, "then" of the second from among the cards left.
    ChooseThen(&'static Choose, &'static Choose),
    /// [`Taken::ChooseThen`] of cards that every player is shown first ([CR 701.20a]): "To
    /// reveal a card, show that card to all players for a brief time." A card that both
    /// picks accept may be either one's. In the Presence of Ages.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    ChooseThenRevealed(&'static Choose, &'static Choose),
    /// [`Taken::Choose`] of the first; "if you don't", of the second, from among the same
    /// cards ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The
    /// controller of the spell or ability follows its instructions in the order written."
    /// Planar Genesis.
    ChooseElse(&'static Choose, &'static Choose),
    /// "Put any number of [cards] with total mana value N or less from among them
    /// [somewhere]". See [`ChooseTotal`].
    ChooseTotal(&'static ChooseTotal),
    /// Put `base` cards into hand, or `instead` if the condition holds before taking any.
    PutIf {
        base: u8,
        condition: &'static Condition,
        instead: u8,
    },
    /// "Put [amount] cards from among them into your hand", the number read as the instruction
    /// applies (see CR 608.2h), or all of them if there are fewer
    /// ([CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)): "If an effect attempts
    /// to do something impossible, it does only as much as possible."
    IntoHand(&'static Amount),
    /// Reveal all the cards, then optionally put one card the filter accepts into hand.
    MayTakeRevealed(Filter),
    /// "You may cast a spell with mana value less than [amount] from among them without paying
    /// its mana cost." The player casts it as the ability resolves (see CR 608.2g), and the
    /// cards not cast are the rest. The outcome is the spell cast.
    MayCastFreeBelow(&'static Amount),
    /// [`Taken::MayCastFreeBelow`] with no limit: "You may cast a spell from among them without
    /// paying its mana cost." Aetherworks Marvel.
    MayCastFree,
    /// "Reveal the top card of your library. You may cast it without paying its mana cost if it's a
    /// spell with [mana value less than amount]. If you don't cast it, put it into your hand", the
    /// last by [`LibraryRest::Hand`]. Rashmi, Eternities Crafter.
    RevealMayCastBelowOrHand(&'static Amount),
    /// "Exile up to [max] [filter] cards from among them, then shuffle. [Chooser] may choose one of
    /// the exiled cards and put it onto the battlefield under their control. Put the rest onto the
    /// battlefield under your control." The outcome is the exiled cards. Dubious Challenge.
    ExileThenShare {
        filter: &'static Filter,
        max: u8,
        chooser: &'static Players,
    },
    /// [`Taken::MayCastFreeBelow`] of cards revealed first (see CR 701.20a), the amount
    /// itself included. Sunbird's Invocation.
    RevealMayCastFreeAtMost(&'static Amount),
    /// Reveal all the cards, then for each card type, optionally put a card of that type
    /// into hand. A card with multiple types can count for any one of them.
    OneOfEachType,
    /// As [`Taken::OneOfEachType`], restricted to card types among noncreature spells the
    /// player cast this turn.
    OneOfEachCastNoncreatureType,
    /// "Reveal the top N cards of your library. For each card type, you may exile a card of
    /// that type from among them." As [`Taken::OneOfEachType`], but the cards are exiled and
    /// linked to the source ([CR 607.2a]), so that later instructions name those still in
    /// exile as [`crate::Objects::ExiledWithThis`]. The outcome is the exiled cards.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExiledOneOfEachType,
    /// "Reveal the top N cards of your library. You may put a creature card and/or a land card
    /// from among them [somewhere]": the filter is a [`Filter::AnyOf`] of the kinds named, and
    /// the player may take one card for each, in their order. The cards taken are moved together,
    /// so permanents enter at the same time ([CR 608.2c]): "The controller of the spell or ability
    /// follows its instructions in the order written." A card of two of the kinds counts for the
    /// one it is taken for. A card taken that could not enter the battlefield goes with the rest,
    /// as after [`Taken::ChooseRevealed`]. Ojer Kaslem, Deepest Growth.
    ///
    /// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
    OneOfEach(&'static Filter, PutTo),
    /// "You may reveal an Angel card, a Demon card, and/or a Dragon card from among them and put
    /// them into your hand": as [`Taken::OneOfEach`], but the cards are only looked at
    /// ([CR 701.20e]), so the other players see the chosen ones alone, each revealed as it goes
    /// to hand ([CR 701.20a]). Kaalia, Zenith Seeker.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    /// [CR 701.20e]: https://yawgatog.com/resources/magic-rules/#R70120e
    OneOfEachLooked(&'static Filter),
    /// One card of each of [`Filter::COLOR_PAIRS`] to hand, all revealed (Niv-Mizzet Reborn).
    OneOfEachColorPair,
    /// "Exile [n] of them face down", or all of them if there are fewer (CR 609.3), as hideaway
    /// says of one
    /// ([CR 702.75a](https://yawgatog.com/resources/magic-rules/#R70275a)): "look at the top N
    /// cards of your library. Exile one of them face down and put the rest on the bottom of
    /// your library in a random order." The player chooses among the cards looked at, and each
    /// is linked to the ability's source as [`crate::Effect::ExileLinked`] links a card, so the
    /// source's other abilities find it as [`crate::Objects::ExiledWithThis`]. The outcome is
    /// the exiled cards. The player who exiled a card keeps knowing it (see CR 406.3), and its
    /// owner does not see it. Shelldock Isle, Mosswort Bridge, Fight Rigging and Rabble Rousing
    /// exile one, and Black Cat, Cunning Thief two.
    FaceDown(u8),
    /// "Reveal the group and put every match at the stated destination": every card is
    /// revealed (CR 701.20a), and each one `filter` accepts goes to `to`, with nothing to
    /// choose. The rest go where the dig's `rest` says. Depala, Pilot Exemplar's "reveal the
    /// top X cards of your library, put all Dwarf and Vehicle cards from among them into your
    /// hand". The outcome is the cards taken.
    RevealAllMatching { filter: Filter, to: PutTo },
    /// "Reveal the top [n] cards. Put a random [card] from among them [somewhere]": every card
    /// is revealed (CR 701.20a), and one of those `filter` accepts, picked uniformly at random,
    /// goes to `to`, with nothing to choose. With none it accepts, nothing is taken. The rest go
    /// where the dig's `rest` says. The outcome is the card taken. Getaway Barrel.
    RandomRevealed { filter: Filter, to: PutTo },
    /// "Reveal the top [n] cards. Put one of them into your hand. Then choose an opponent. They
    /// put one on the bottom of your library. Then you put one into your hand", and so on in
    /// turn until the last goes to your hand, as Memories Returning says (see CR 608.2c: "The
    /// controller of the spell or ability follows its instructions in the order written").
    /// `other` is who takes turns with you. With fewer cards the order is the same and stops
    /// when none is left (CR 609.3).
    Alternate { other: Players },
    /// "Separate them into a face-down pile and a face-up pile. An opponent chooses one of those
    /// piles. Put that pile into your hand and the other into your graveyard." The player who
    /// looked puts each card into one pile ([CR 700.3a]): "Each of the affected objects must be
    /// put into exactly one of those piles, unless the effect specifies otherwise." `chooser` is
    /// who chooses a pile: with [`Players::EachOpponent`], the player picks which opponent (see
    /// CR 608.2d). It is a reference because a second [`Players`] held here would make every
    /// [`Effect`] larger. The outcome is the cards of the pile put into the hand.
    ///
    /// [CR 700.3a]: https://yawgatog.com/resources/magic-rules/#R7003a
    FaceDownPile { chooser: &'static Players },
    /// "Reveal the top five cards of your library and separate them into two piles. An opponent
    /// chooses one of those piles. Put that pile into your hand and the other into your
    /// graveyard": every card is revealed first, then the piles are made and chosen as for
    /// [`Taken::FaceDownPile`], but both lie face up. The outcome is the cards of the other pile
    /// that reached the graveyard, which a "for each card put into your graveyard this way"
    /// counts as [`Amount::ThatMany`]. Intrude on the Mind.
    RevealedPiles { chooser: &'static Players },
    /// Like [`Taken::RevealedPiles`], but the player puts one card from the chosen pile into
    /// their hand and all other revealed cards on the bottom of their library in any order.
    OneFromRevealedPileRestBottom { chooser: &'static Players },
    /// "Choose an opponent. They look at the top [n] cards of your library and separate them into
    /// a face-down pile and a face-up pile. Put one pile into your hand and the other into your
    /// graveyard": [`Taken::FaceDownPile`] with the roles swapped. `separator` looks and makes
    /// the piles ([CR 700.3a]), and the player whose library it is chooses the pile. With
    /// [`Players::EachOpponent`], that player picks which opponent. The outcome is the cards of
    /// the pile put into the hand. Sauron's Ransom.
    ///
    /// [CR 700.3a]: https://yawgatog.com/resources/magic-rules/#R7003a
    SeparatedBy { separator: &'static Players },
    /// [`Taken::RevealedPiles`] with the roles swapped: "An opponent separates those cards".
    OpponentSeparatesPiles,
    /// Two piles of the look's count each, exiled face down, of which `chooser` picks yours.
    ExiledPiles { chooser: &'static Players },
    /// "Exile any number of them in a face-down pile and the rest in a face-up pile. Defending
    /// player chooses one of those piles. Put that pile into your hand": the player who looked
    /// makes the piles, either of which may be empty ([CR 700.3d]), and `chooser` picks one of
    /// them, seeing the cards of the face-up pile and how many the other has. The pile that was not
    /// chosen stays in exile, its cards face down if they were, so the look's rest, which is
    /// [`LibraryRest::Graveyard`] as for the other piles, names no card. The outcome is the cards
    /// of the pile put into the hand. The Celestial Toymaker.
    ///
    /// [CR 700.3d]: https://yawgatog.com/resources/magic-rules/#R7003d
    ExiledFaceDownPile { chooser: &'static Players },
}

/// "Put [objects] onto the battlefield", or "return" them there from a graveyard or exile:
/// the general zone change to the battlefield ([`crate::Effect::PutOntoBattlefield`]).
/// Each object goes from whatever zone it is in, all at once, as a new object (CR 400.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PutOnto {
    pub objects: Objects,
    /// Under whose control: one player, such as [`Players::You`] for "under your control",
    /// or `None` for "under its owner's control"
    /// ([CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)): "If an effect
    /// instructs a player to put an object onto the battlefield, that object enters the
    /// battlefield under that player's control unless the effect states otherwise."
    ///
    /// [`Players::EachOpponent`] is "under an opponent's control" (Zuko, Conflicted): with
    /// several opponents, the controller of the effect chooses which as it is applied (see
    /// CR 608.2d).
    pub under: Option<Players>,
    /// "Tapped".
    pub tapped: bool,
    /// Each permanent remembers that an ability of this object put it onto the battlefield,
    /// for [`crate::TargetSpec::put_with_this`] and [`Objects::PutOntoBattlefieldWithThis`].
    pub linked: bool,
    /// "And attacking": what each permanent attacks as it enters, or `None` for not in combat
    /// ([CR 508.4]): "If a creature is put onto the battlefield attacking, its controller
    /// chooses which defending player, planeswalker a defending player controls, or battle a
    /// defending player protects it's attacking as it enters the battlefield (unless the effect
    /// that put it onto the battlefield specifies what it's attacking)." It was never declared
    /// as an attacker, so nothing that triggers on attacking does.
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    pub attacking: Option<Attacking>,
    /// "With a [kind] counter on it": counters each permanent enters with, there as it
    /// arrives ([CR 122.6]): "Some spells and abilities refer to counters being put on an
    /// object. This refers to putting counters on that object while it’s on the battlefield
    /// and also to an object that’s given counters as it enters the battlefield." Gemstone
    /// Caverns enters with a luck counter this way. Several kinds are all there as it arrives
    /// ("with a hexproof counter and an indestructible counter on it"), each kind once and at
    /// most [`MOST_ARRIVAL_COUNTERS`] of them. Each number is read before anything moves, and one
    /// of 0 gives no counter ("with one fewer revival counter on it"). Empty for none.
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    pub counters: &'static [(CounterKind, Amount)],
    /// "It's a Skeleton in addition to its other types and has no abilities": changes each
    /// permanent enters with and keeps as long as it stays. "It's an enchantment" sets its card
    /// types, and "each of them is a 1/1 Spirit in addition to its other types" sets base power
    /// and toughness and adds a subtype. "It's a Treasure artifact with "..."" sets both and
    /// grants an ability of the face that says it. "It's an Aura enchantment with enchant creature
    /// you control" does the same with a granted enchant ability, and the player whose control it
    /// enters under chooses what it enchants ([`crate::enters_as_aura`]). "She's a land named Moon"
    /// sets the name too, which is then its only one (see CR 612.8). It never has what they take away on
    /// the battlefield, so nothing that says about entering happens
    /// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)): "check the
    /// characteristics of the permanent as it would exist on the battlefield". Empty for none.
    pub changed: &'static [Modification],
    /// "If that card is an enchantment card, it enters tapped and attacking": what every card
    /// must pass, read before any moves, for `tapped` and `attacking` to apply; otherwise
    /// they enter untapped and attack nothing. `None` always applies them.
    pub attacking_if: Option<&'static Filter>,
    /// "It enters with two additional +1/+1 counters on it if it's a creature": what each
    /// permanent must be for it to be given `counters`, at least one of these card types.
    /// `None` always gives them.
    ///
    /// It asks about the permanent as it enters and not about the card it was
    /// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)): "check the
    /// characteristics of the permanent as it would exist on the battlefield". Grist, the Hunger
    /// Tide is a creature card in a graveyard but enters as a planeswalker only, and a God
    /// enters as no creature while its controller's devotion is too low.
    pub counters_if: Option<Types>,
}

/// The most kinds of counter one effect gives a permanent as it arrives ([`PutOnto::counters`]).
pub const MOST_ARRIVAL_COUNTERS: usize = 3;

impl PutOnto {
    /// How each permanent arrives: tapped, attacking and with counters, as for a token
    /// ([`Arrival`]).
    pub const fn arrival(&self) -> Arrival {
        Arrival {
            tapped: self.tapped,
            attacking: self.attacking,
            counters: self.counters,
            attached_to: None,
        }
    }
}

/// Whether a destroyed permanent may be regenerated
/// ([CR 701.19c](https://yawgatog.com/resources/magic-rules/#R70119c)): "Effects that say that a
/// permanent can't be regenerated don't preclude such abilities from being activated or such
/// spells from being cast; rather, they cause regeneration shields to not be applied."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Regeneration {
    /// A regeneration shield applies, as it does to most destruction.
    Allowed,
    /// "[It] can't be regenerated": no regeneration shield applies.
    Forbidden,
}
