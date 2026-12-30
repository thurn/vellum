//! [`CostKeyword`]: the keywords that name another way to pay for a spell, each with its rules
//! in one table that [`CastingOption::Keyed`] and [`CastingOption::KeyedParts`] read, and [`ReducingKeyword`]: the keywords whose
//! cost a chosen object reduces, read by [`CastingOption::Reduced`].

use crate::characteristics::{Subtype, Types};
use crate::cost::{CostAction, CostPart};
use crate::definition::Face;
use crate::effect::{Amount, Comparison, Condition, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::AbilityIx;
use crate::mana::ManaCost;

use super::{CastingKind, CastingOption};

/// A keyword that names a way to cast a spell for another cost. Its rules are in the table of
/// `const fn`s below, so one [`CastingOption::Keyed`] arm in each reader serves them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CostKeyword {
    /// Spectacle ([CR 702.137a](https://yawgatog.com/resources/magic-rules/#R702137a)): "“Spectacle
    /// [cost]” means “You may pay [cost] rather than pay this spell’s mana cost if an opponent lost
    /// life this turn.”" Light Up the Stage, Skewer the Critics and Rix Maadi Reveler have it.
    Spectacle,
    /// Surge ([CR 702.117a](https://yawgatog.com/resources/magic-rules/#R702117a)): "“Surge [cost]”
    /// means “You may pay [cost] rather than pay this spell’s mana cost as you cast this spell if
    /// you or one of your teammates has cast another spell this turn.”" Crush of Tentacles and
    /// Reckless Bushwhacker have it.
    Surge,
    /// Web-slinging ([CR 702.188a](https://yawgatog.com/resources/magic-rules/#R702188a)):
    /// "“Web-slinging [cost]” means “You may cast this spell by paying [cost] and returning a
    /// tapped creature you control to its owner’s hand rather than paying its mana cost.”"
    /// Spider-Man, Web-Slinger and Silk, Web Weaver have it.
    WebSlinging,
    /// Sneak ([CR 702.190a](https://yawgatog.com/resources/magic-rules/#R702190a)): "“Sneak [cost]”
    /// means “Any time you could cast an instant during your declare blockers step, you may cast
    /// this spell by paying [cost] and returning an unblocked creature you control to its owner’s
    /// hand rather than paying this spell’s mana cost.”" Donatello's Technique and Foot Ninjas have
    /// it. Its cast is offered only in its window ([`CostKeyword::window`]).
    Sneak,
    /// Jump-start ([CR 702.133a](https://yawgatog.com/resources/magic-rules/#R702133a)):
    /// "“Jump-start” means “You may cast this card from your graveyard if the resulting spell is an
    /// instant or sorcery spell by discarding a card as an additional cost to cast it” and “If this
    /// spell was cast using its jump-start ability, exile this card instead of putting it anywhere
    /// else any time it would leave the stack.”" Chemister's Insight and Radical Idea have it. Its
    /// option's mana cost is [`crate::mana::ManaCost::NONE`]: the face's own mana cost is paid.
    JumpStart,
    /// Mayhem ([CR 702.187b](https://yawgatog.com/resources/magic-rules/#R702187b)): "“Mayhem
    /// [cost]” means “As long as you discarded this card this turn, you may cast it from your
    /// graveyard by paying [cost] rather than paying its mana cost.”" Raging Goblinoids and
    /// Electro's Bolt have it. The card keeps its own timing, and the spell is not exiled as it
    /// leaves the stack.
    Mayhem,
    /// Freerunning ([CR 702.173a](https://yawgatog.com/resources/magic-rules/#R702173a)):
    /// "“Freerunning [cost]” means “You may pay [cost] rather than pay this spell’s mana cost if a
    /// player was dealt combat damage this turn by a creature that, at the time it dealt that
    /// damage, was an Assassin creature or a commander under your control.”" Eagle Vision has it.
    /// It changes no timing: a sorcery is still cast only when a sorcery could be.
    Freerunning,
    /// Prowl ([CR 702.76a](https://yawgatog.com/resources/magic-rules/#R70276a)): "“Prowl [cost]”
    /// means “You may pay [cost] rather than pay this spell’s mana cost if a player was dealt
    /// combat damage this turn by a source that, at the time it dealt that damage, was under your
    /// control and had any of this spell’s creature types.”" Latchkey Faerie and Morsel Theft have
    /// it. It changes no timing.
    Prowl,
    /// Beam me up ([CR 702.196a](https://yawgatog.com/resources/magic-rules/#R702196a)): "“Beam me
    /// up [cost]” means “You may cast this card from your graveyard if the resulting spell is an
    /// instant or sorcery spell by paying [cost] and returning a creature you control to its
    /// owner’s hand rather than paying its mana cost” and “If the beam me up cost was paid, exile
    /// this card instead of putting it anywhere else any time it would leave the stack.”" Open
    /// Communications and Energize have it. The creature may be tapped, and the card keeps its own
    /// timing.
    BeamMeUp {
        /// Whether what gives the card beam me up can't be the creature returned, as Scotty,
        /// Miracle Worker's "Scotty can't be beamed up to cast a spell this way." says
        /// ([`crate::Modification::GrantBeamMeUp`]). The beam me up that a card prints has no
        /// such source.
        not_granter: bool,
    },
}

/// When a keyword's cost may be paid besides when its spell could be cast anyway.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CastWindow {
    /// Sneak's: "Any time you could cast an instant during your declare blockers step".
    DeclareBlockersYours,
}

/// "An opponent lost life this turn": at least one opponent of the caster did.
static OPPONENT_LOST_LIFE: Condition = Condition::Compare(
    Amount::PlayersWho(
        Players::EachOpponent,
        &Condition::LostLifeThisTurn(Players::You),
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

/// Freerunning's sources: "an Assassin creature or a commander". The commander may be another
/// player's.
static ASSASSIN_OR_COMMANDER: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Assassin),
    ]),
    Filter::Commander,
]);

/// "A player was dealt combat damage this turn by a creature that, at the time it dealt that
/// damage, was an Assassin creature or a commander under your control."
static DEALT_DAMAGE_WITH_ASSASSIN: Condition = Condition::DealtCombatDamageWith {
    players: Players::You,
    sources: &ASSASSIN_OR_COMMANDER,
};

/// Web-slinging's return: "returning a tapped creature you control to its owner's hand".
static WEB_SLINGING_PARTS: [CostPart; 1] = [CostPart::return_to_hand(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Tapped,
    Filter::Whose(&Players::You),
]))];

/// Sneak's return: "returning an unblocked creature you control to its owner's hand", which
/// is ninjutsu's return without its reveal.
static SNEAK_PARTS: [CostPart; 1] = [CostPart::return_to_hand(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Unblocked,
    Filter::Attacking,
    Filter::Whose(&Players::You),
]))];

/// Beam me up's return: "returning a creature you control to its owner's hand".
static BEAM_ME_UP_PARTS: [CostPart; 1] = [CostPart::beam_up(false)];

/// The return of a beam me up that an effect gives, whose source can't pay for it.
static BEAM_UP_ANOTHER_PARTS: [CostPart; 1] = [CostPart::beam_up(true)];

/// Jump-start's additional cost: "discarding a card".
static JUMP_START_PARTS: [CostPart; 1] = [CostPart::discard(Filter::Any)];

impl CostKeyword {
    /// Every keyword, in the order of the list.
    pub const ALL: [CostKeyword; 9] = [
        CostKeyword::Spectacle,
        CostKeyword::Surge,
        CostKeyword::WebSlinging,
        CostKeyword::Sneak,
        CostKeyword::JumpStart,
        CostKeyword::Mayhem,
        CostKeyword::Freerunning,
        CostKeyword::Prowl,
        CostKeyword::BeamMeUp { not_granter: false },
    ];

    /// The condition under which the keyword's cost may be paid, read for the caster as the
    /// cost is proposed (see CR 601.2b): spectacle's "an opponent lost life this turn",
    /// surge's [`Condition::CAST_ANOTHER_SPELL_THIS_TURN`], mayhem's
    /// [`Condition::DISCARDED_THIS_TURN`], freerunning's combat damage dealt with an Assassin
    /// or a commander, and prowl's [`Condition::DealtCombatDamageWithTypeOfThis`].
    pub const fn condition(self) -> Option<&'static Condition> {
        match self {
            CostKeyword::Spectacle => Some(&OPPONENT_LOST_LIFE),
            CostKeyword::Surge => Some(&Condition::CAST_ANOTHER_SPELL_THIS_TURN),
            CostKeyword::Mayhem => Some(&Condition::DISCARDED_THIS_TURN),
            CostKeyword::Freerunning => Some(&DEALT_DAMAGE_WITH_ASSASSIN),
            CostKeyword::Prowl => Some(&Condition::DealtCombatDamageWithTypeOfThis),
            CostKeyword::WebSlinging
            | CostKeyword::Sneak
            | CostKeyword::JumpStart
            | CostKeyword::BeamMeUp { .. } => None,
        }
    }

    /// The zone its card is cast from: the graveyard for jump-start, mayhem and beam me up,
    /// else the hand.
    pub const fn zone(self) -> Zone {
        match self {
            CostKeyword::JumpStart | CostKeyword::Mayhem | CostKeyword::BeamMeUp { .. } => {
                Zone::Graveyard
            }
            CostKeyword::Spectacle
            | CostKeyword::Surge
            | CostKeyword::WebSlinging
            | CostKeyword::Sneak
            | CostKeyword::Freerunning
            | CostKeyword::Prowl => Zone::Hand,
        }
    }

    /// The parts of its cost that are not mana.
    pub const fn parts(self) -> &'static [CostPart] {
        match self {
            CostKeyword::WebSlinging => &WEB_SLINGING_PARTS,
            CostKeyword::Sneak => &SNEAK_PARTS,
            CostKeyword::JumpStart => &JUMP_START_PARTS,
            CostKeyword::BeamMeUp { not_granter: false } => &BEAM_ME_UP_PARTS,
            CostKeyword::BeamMeUp { not_granter: true } => &BEAM_UP_ANOTHER_PARTS,
            CostKeyword::Spectacle
            | CostKeyword::Surge
            | CostKeyword::Mayhem
            | CostKeyword::Freerunning
            | CostKeyword::Prowl => &[],
        }
    }

    /// Whether its cost is paid rather than the mana cost (see CR 118.9). Only jump-start's
    /// discard is paid on top of the mana cost.
    pub const fn alternative(self) -> bool {
        !matches!(self, CostKeyword::JumpStart)
    }

    /// Whether a spell cast with it is exiled whenever it would leave the stack: jump-start's
    /// and beam me up's.
    pub const fn exiles_on_leave(self) -> bool {
        matches!(self, CostKeyword::JumpStart | CostKeyword::BeamMeUp { .. })
    }

    /// Whether it casts its card only "if the resulting spell is an instant or sorcery spell":
    /// jump-start's and beam me up's.
    pub const fn casts_only_instants_and_sorceries(self) -> bool {
        matches!(self, CostKeyword::JumpStart | CostKeyword::BeamMeUp { .. })
    }

    /// When else it may be cast: sneak's declare blockers step.
    pub const fn window(self) -> Option<CastWindow> {
        match self {
            CostKeyword::Sneak => Some(CastWindow::DeclareBlockersYours),
            CostKeyword::Spectacle
            | CostKeyword::Surge
            | CostKeyword::WebSlinging
            | CostKeyword::JumpStart
            | CostKeyword::Mayhem
            | CostKeyword::Freerunning
            | CostKeyword::Prowl
            | CostKeyword::BeamMeUp { .. } => None,
        }
    }

    /// Whether a rule change may give this cost of the keyword, to spells or, `in_graveyard`, to cards
    /// in a graveyard. A way to cast in a window of its own is given only there, where the window finds
    /// it, and any other only to spells. No code asks for the X of a granted cost.
    pub(crate) const fn may_be_given(self, cost: ManaCost, in_graveyard: bool) -> bool {
        self.alternative() && self.window().is_some() == in_graveyard && cost.x == 0
    }

    /// The kind a card asks about later: "if this spell's spectacle cost was paid" (Rix Maadi
    /// Reveler), "if this spell's surge cost was paid" (Crush of Tentacles), "if it was cast
    /// using web-slinging", "if its sneak cost was paid" (Turncoat Kunoichi) and "if this
    /// spell's mayhem cost was paid" (Sandman's Quicksand). Nothing asks
    /// whether jump-start or beam me up was used.
    pub const fn kind(self) -> Option<CastingKind> {
        match self {
            CostKeyword::Spectacle => Some(CastingKind::Spectacle),
            CostKeyword::Surge => Some(CastingKind::Surge),
            CostKeyword::WebSlinging => Some(CastingKind::WebSlinging),
            CostKeyword::Sneak => Some(CastingKind::Sneak),
            CostKeyword::JumpStart | CostKeyword::BeamMeUp { .. } => None,
            CostKeyword::Mayhem => Some(CastingKind::Mayhem),
            CostKeyword::Freerunning => Some(CastingKind::Freerunning),
            CostKeyword::Prowl => Some(CastingKind::Prowl),
        }
    }

    /// The keyword's name and its reminder text as the card store prints it. `{cost}` in the
    /// reminder stands for the keyword's mana cost, and `{types}` for the creature types that the
    /// card prints: "a Goblin or Rogue".
    pub const fn words(self) -> (&'static str, &'static str) {
        match self {
            CostKeyword::Spectacle => (
                "Spectacle",
                "You may cast this spell for its spectacle cost rather than its mana cost if \
                 an opponent lost life this turn.",
            ),
            CostKeyword::Surge => (
                "Surge",
                "You may cast this spell for its surge cost if you or a teammate has cast \
                 another spell this turn.",
            ),
            CostKeyword::WebSlinging => (
                "Web-slinging",
                "You may cast this spell for {cost} if you also return a tapped creature you \
                 control to its owner's hand.",
            ),
            CostKeyword::Sneak => (
                "Sneak",
                "You may cast this spell for {cost} if you also return an unblocked attacker \
                 you control to hand during the declare blockers step.",
            ),
            CostKeyword::JumpStart => (
                "Jump-start",
                "You may cast this card from your graveyard by discarding a card in addition \
                 to paying its other costs. Then exile this card.",
            ),
            CostKeyword::Mayhem => (
                "Mayhem",
                "You may cast this card from your graveyard for {cost} if you discarded it \
                 this turn. Timing rules still apply.",
            ),
            CostKeyword::Freerunning => (
                "Freerunning",
                "You may cast this spell for its freerunning cost if you dealt combat damage to \
                 a player this turn with an Assassin or commander.",
            ),
            CostKeyword::Prowl => (
                "Prowl",
                "You may cast this for its prowl cost if you dealt combat damage to a player \
                 this turn with {types}.",
            ),
            CostKeyword::BeamMeUp { .. } => (
                "Beam me up",
                "You may cast this card from your graveyard for {cost} if you also return a \
                 creature you control to its owner's hand. Then exile this spell.",
            ),
        }
    }
}

impl CastingOption {
    /// Squad ([CR 702.157a]): "“Squad [cost]” means “As an additional cost to cast this spell,
    /// you may pay [cost] any number of times” and “When this creature enters, if its squad cost
    /// was paid, create a token that’s a copy of it for each time its squad cost was paid.”" As
    /// a card file writes "Squad {2}": `CastingOption::squad(mana("{2}"))`, beside
    /// [`crate::Ability::SQUAD`], the entering half. The count is asked as multikicker's is and
    /// kept as the times the spell was kicked ([`crate::PaidAmount::TimesKicked`]), but squad's cost
    /// is no kicker cost, so the spell is not "kicked" ([`CastingOption::kind`] is `None`).
    /// Powder Ganger and Galadhrim Brigade have it.
    ///
    /// [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a
    pub const fn squad(cost: ManaCost) -> CastingOption {
        CastingOption::Squad(cost)
    }

    /// Squad whose cost includes parts that are not mana ([CR 702.157a]): "“Squad—[cost]” means
    /// “As an additional cost to cast this spell, you may pay [cost] any number of times” and
    /// “When this creature enters, if its squad cost was paid, create a token that’s a copy of
    /// it for each time its squad cost was paid.”" As a card file writes "Squad—Exile four cards
    /// from your graveyard." or "Squad—{1}, Discard a card.": `CastingOption::squad_cost(&COST)`,
    /// beside [`crate::Ability::SQUAD`].
    ///
    /// [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a
    pub const fn squad_cost(cost: &'static crate::cost::Cost) -> CastingOption {
        CastingOption::SquadCost(cost)
    }

    /// Replicate whose cost is one part and no mana ([CR 702.56a]): "“Replicate [cost]” means “As
    /// an additional cost to cast this spell, you may pay [cost] any number of times”". As a card
    /// file writes "Replicate—Tap an untapped Dalek you control.":
    /// `CastingOption::replicate_paying(&[CostPart::tap_n(Filter::Subtype(Subtype::Dalek), 1)])`,
    /// beside [`crate::Ability::replicate`]. Each payment takes objects of its own, all of them
    /// chosen together.
    ///
    /// [CR 702.56a]: https://yawgatog.com/resources/magic-rules/#R70256a
    pub const fn replicate_paying(part: &'static [CostPart; 1]) -> CastingOption {
        CastingOption::Replicate {
            cost: ManaCost::NONE,
            parts: part,
        }
    }

    /// A way to cast the spell whose keyword names an action and no mana
    /// ([`CastingOption::KeyedParts`]), as a card file writes it: "Freerunning—Return a blue
    /// creature you control to its owner's hand." is `CastingOption::keyed_parts` of
    /// [`CostKeyword::Freerunning`] and that return.
    pub const fn keyed_parts(keyword: CostKeyword, parts: &'static [CostPart]) -> CastingOption {
        CastingOption::KeyedParts { keyword, parts }
    }

    /// "Beam me up [cost]" ([`CostKeyword::BeamMeUp`]), as a card file writes it: "Beam me up
    /// {2}{U}" is `CastingOption::beam_me_up(mana("{2}{U}"))`.
    pub const fn beam_me_up(cost: ManaCost) -> CastingOption {
        CastingOption::keyed(CostKeyword::BeamMeUp { not_granter: false }, cost)
    }

    /// The keyword of the [`CostKeyword`] table that names this way to cast, whether its cost is
    /// mana ([`CastingOption::Keyed`]) or an action ([`CastingOption::KeyedParts`]).
    pub const fn cost_keyword(self) -> Option<CostKeyword> {
        if let CastingOption::Keyed { keyword, .. } | CastingOption::KeyedParts { keyword, .. } =
            self
        {
            Some(keyword)
        } else {
            None
        }
    }
}

impl Face {
    /// Whether the face prints `keyword` with some cost.
    pub fn prints_keyword(&self, keyword: CostKeyword) -> bool {
        (self.casting.iter()).any(|option| option.cost_keyword() == Some(keyword))
    }
}

/// A keyword whose cost is reduced by an object chosen as it is proposed: emerge's sacrifice
/// reduces it by the permanent's mana value, harmonize's tap by the creature's power, and
/// offering's sacrifice by the permanent's mana cost. One [`CastingOption::Reduced`] serves
/// them all, through the table below.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReducingKeyword {
    /// Emerge ([CR 702.119a](https://yawgatog.com/resources/magic-rules/#R702119a)):
    /// "'Emerge [cost]' means 'You may cast this spell by paying [cost] and sacrificing a
    /// creature rather than paying its mana cost' and 'If you chose to pay this spell's emerge
    /// cost, its total cost is reduced by an amount of generic mana equal to the sacrificed
    /// creature's mana value.'" Elder Deep-Fiend and Crabomination have it.
    Emerge,
    /// Harmonize ([CR 702.180a](https://yawgatog.com/resources/magic-rules/#R702180a)): "“You
    /// may cast this card from your graveyard by paying [cost] and tapping up to one untapped
    /// creature you control rather than paying this spell’s mana cost,” “If you cast this spell
    /// using its harmonize ability, its total cost is reduced by an amount of generic mana
    /// equal to the tapped creature’s power,” and “If the harmonize cost was paid, exile this
    /// card instead of putting it anywhere else any time it would leave the stack.”" Mammoth
    /// Bellow and Channeled Dragonfire have it. The tapped creature's power reduces generic
    /// mana alone, never the cost's colored symbols, and a power of 0 or less reduces nothing.
    /// The card keeps its timing: a sorcery is cast this way only when a sorcery could be.
    Harmonize,
    /// Offering ([CR 702.48a](https://yawgatog.com/resources/magic-rules/#R70248a)): "“[Quality]
    /// offering” means “As an additional cost to cast this spell, you may sacrifice a [quality]
    /// permanent. If you chose to pay the additional cost, this spell’s total cost is reduced by
    /// the sacrificed permanent’s mana cost, and you may cast this spell any time you could cast
    /// an instant.”" The mana cost is still paid, so it is the one keyword here that is no
    /// alternative cost. Patron of the Moon has it.
    Offering,
}

/// Harmonize's tap: "tapping up to one untapped creature you control".
static HARMONIZE_PARTS: [CostPart; 1] = [CostPart::tap_up_to_one(Filter::Types(Types::CREATURE))];

impl ReducingKeyword {
    /// What its cost does to the chosen object: emerge and offering sacrifice it, harmonize taps
    /// it.
    pub const fn action(self) -> CostAction {
        match self {
            ReducingKeyword::Emerge | ReducingKeyword::Offering => CostAction::Sacrifice,
            ReducingKeyword::Harmonize => CostAction::Tap,
        }
    }

    /// What of the chosen object reduces the cost: emerge's mana value, harmonize's power,
    /// offering's mana cost.
    pub const fn measure(self) -> ReducedBy {
        match self {
            ReducingKeyword::Emerge => ReducedBy::ManaValue,
            ReducingKeyword::Harmonize => ReducedBy::Power,
            ReducingKeyword::Offering => ReducedBy::ManaCost,
        }
    }

    /// Whether its cost is paid rather than the mana cost, as emerge's and harmonize's are.
    /// Offering's sacrifice is paid in addition to the mana cost, which it reduces.
    pub const fn alternative(self) -> bool {
        !matches!(self, ReducingKeyword::Offering)
    }

    /// Whether a spell cast with it may be cast any time its caster could cast an instant:
    /// offering's.
    pub const fn as_instant(self) -> bool {
        matches!(self, ReducingKeyword::Offering)
    }

    /// The zone its card is cast from: the hand for emerge and offering, the graveyard for
    /// harmonize.
    pub const fn zone(self) -> Zone {
        match self {
            ReducingKeyword::Emerge | ReducingKeyword::Offering => Zone::Hand,
            ReducingKeyword::Harmonize => Zone::Graveyard,
        }
    }

    /// The kind of cost an effect asks about, "if this creature's emerge cost was paid": emerge's
    /// alone, since no card asks whether harmonize or offering was paid.
    pub const fn kind(self) -> Option<CastingKind> {
        match self {
            ReducingKeyword::Emerge => Some(CastingKind::Emerge),
            ReducingKeyword::Harmonize | ReducingKeyword::Offering => None,
        }
    }

    /// Whether the object may be left unchosen: harmonize taps "up to one" creature, while
    /// emerge must sacrifice one ([CR 702.119a](https://yawgatog.com/resources/magic-rules/#R702119a)),
    /// and so must a spell cast with offering.
    pub const fn up_to(self) -> bool {
        matches!(self, ReducingKeyword::Harmonize)
    }

    /// Whether a spell cast with it is exiled whenever it would leave the stack: harmonize's.
    pub const fn exiles_on_leave(self) -> bool {
        matches!(self, ReducingKeyword::Harmonize)
    }

    /// The keyword's name and, for harmonize, its reminder text as the card store prints it.
    /// Emerge's and offering's lines print no reminder text.
    pub const fn words(self) -> (&'static str, Option<&'static str>) {
        match self {
            ReducingKeyword::Offering => ("offering", None),
            ReducingKeyword::Emerge => ("Emerge", None),
            ReducingKeyword::Harmonize => (
                "Harmonize",
                Some(
                    "You may cast this card from your graveyard for its harmonize cost. You may \
                     tap a creature you control to reduce that cost by {X}, where X is its \
                     power. Then exile this spell.",
                ),
            ),
        }
    }
}

/// What of the object chosen for a [`ReducingKeyword`]'s cost reduces it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReducedBy {
    /// Its mana value, emerge's.
    ManaValue,
    /// Its power, harmonize's. A power of 0 or less reduces nothing.
    Power,
    /// Its mana cost, offering's
    /// ([CR 702.48c](https://yawgatog.com/resources/magic-rules/#R70248c)): "Generic mana in the
    /// sacrificed permanent’s mana cost reduces generic mana in the spell’s total cost. Colored
    /// and colorless mana in the sacrificed permanent’s mana cost reduces mana of the same type in
    /// spell’s total cost, and any excess reduces that much generic mana in spell’s total cost." A permanent with no mana cost, as most tokens are, reduces nothing.
    ManaCost,
}

impl CastingOption {
    /// "Emerge [cost]" or "Emerge from [quality] [cost]", whose `parts` is the one sacrifice,
    /// of a creature or, for "Emerge from [quality]"
    /// ([CR 702.119b](https://yawgatog.com/resources/magic-rules/#R702119b)), of a permanent of
    /// that quality. Elder Deep-Fiend and Crabomination sacrifice a creature.
    pub const fn emerge(cost: ManaCost, parts: &'static [CostPart]) -> CastingOption {
        CastingOption::Reduced {
            keyword: ReducingKeyword::Emerge,
            cost,
            parts,
        }
    }

    /// "[Quality] offering", whose `parts` is the one sacrifice, of a permanent of that quality
    /// ([`ReducingKeyword::Offering`]). It adds no mana: the spell costs its own mana cost, which
    /// the sacrificed permanent's mana cost reduces.
    pub const fn offering(parts: &'static [CostPart]) -> CastingOption {
        CastingOption::Reduced {
            keyword: ReducingKeyword::Offering,
            cost: ManaCost::NONE,
            parts,
        }
    }

    /// "Harmonize [cost]", which taps up to one untapped creature its caster controls.
    pub const fn harmonize(cost: ManaCost) -> CastingOption {
        CastingOption::Reduced {
            keyword: ReducingKeyword::Harmonize,
            cost,
            parts: &HARMONIZE_PARTS,
        }
    }
}

/// A keyword whose cost, paid rather than the mana cost, changes the spell's text. The changed
/// text is another spell ability the face lists, which [`CastingOption::Rewritten`] names, so
/// one arm in each reader serves both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RewritingKeyword {
    /// Overload ([CR 702.96a]): "Overload [cost]" means "You may choose to pay [cost] rather
    /// than pay this spell's mana cost" and "If you chose to pay this spell's overload cost,
    /// change its text by replacing all instances of the word 'target' with the word
    /// 'each.'" Damn and Winds of Abandon have it.
    ///
    /// [CR 702.96a]: https://yawgatog.com/resources/magic-rules/#R70296a
    Overload,
    /// Cleave ([CR 702.148a]): "“Cleave [cost]” means “You may cast this spell by paying
    /// [cost] rather than paying its mana cost” and “If this spell’s cleave cost was paid,
    /// change its text by removing all text found within square brackets in the spell’s
    /// rules text.”" Fierce Retribution, Path of Peril and Wash Away have it.
    ///
    /// [CR 702.148a]: https://yawgatog.com/resources/magic-rules/#R702148a
    Cleave,
}

impl RewritingKeyword {
    /// The kind a card asks about later: "if it was overloaded" reads
    /// [`CastingKind::Overload`]. Nothing asks whether a cleave cost was paid.
    pub const fn kind(self) -> Option<CastingKind> {
        match self {
            RewritingKeyword::Overload => Some(CastingKind::Overload),
            RewritingKeyword::Cleave => None,
        }
    }

    /// The keyword's name, the reminder text the card store prints after its cost, and
    /// whether its line is the first of the text (cleave) or the last (overload).
    pub const fn words(self) -> (&'static str, Option<&'static str>, bool) {
        match self {
            RewritingKeyword::Overload => ("Overload", None, false),
            RewritingKeyword::Cleave => (
                "Cleave",
                Some(
                    "You may cast this spell for its cleave cost. If you do, remove the words \
                     in square brackets.",
                ),
                true,
            ),
        }
    }
}

impl CastingOption {
    /// "Overload [cost]", whose changed text is the face's ability at `ability`, counting
    /// from 0, as a card file writes it.
    pub const fn overload(cost: ManaCost, ability: u8) -> CastingOption {
        CastingOption::Rewritten {
            keyword: RewritingKeyword::Overload,
            cost,
            ability: AbilityIx::new(ability),
        }
    }

    /// "Cleave [cost]", whose text without its bracketed words is the face's ability at
    /// `ability`, counting from 0, as a card file writes it: Fierce Retribution's "Cleave
    /// {5}{W}" is `CastingOption::cleave(mana("{5}{W}"), 1)`.
    pub const fn cleave(cost: ManaCost, ability: u8) -> CastingOption {
        CastingOption::Rewritten {
            keyword: RewritingKeyword::Cleave,
            cost,
            ability: AbilityIx::new(ability),
        }
    }
}
