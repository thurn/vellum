//! An ability of a face: its interface as data, and what it does.

use crate::ManaGain;
use crate::continuous::{LayerSpec, ManaChange, Replacement, RuleChange};
use crate::cost::{Cost, CostPart};
use crate::effect::{Condition, Effect, Players};
use crate::ids::ZoneSet;
use crate::mana::{ManaSet, Term};
use crate::target::TargetSpec;
use crate::trigger::Trigger;

mod absorb;
mod accessors;
mod activation_paid;
mod attack_keywords;
mod backup;
mod behavior;
mod block_keywords;
mod cast_keywords;
mod cast_reads;
mod chapter;
mod combat_triggers;
mod commander;
mod companion;
mod day_night;
mod designation;
mod drafting;
mod embalmed_copy;
mod exert;
mod graveyard_play;
mod inspect;
mod keywords;
mod leveler;
mod limit;
mod lingering;
mod modal;
mod mounts;
mod of_kind;
mod siege;
mod sized;
mod speed;
mod then;
mod zones;

pub use absorb::ABSORB_MOST;
pub use attack_keywords::{MOBILIZE_SACRIFICE, MYRIAD_EXILE};
pub use behavior::{Behavior, Custom, Says};
pub use block_keywords::{BUSHIDO_MOST, FRENZY_MOST, RAMPAGE_MOST};
pub use combat_triggers::{AFFLICT_MOST, POISONOUS_MOST};
pub use commander::{CommanderKeyword, Rulebreaker};
pub use companion::{DeckCondition, DeckRule};
pub use designation::Designation;
pub use drafting::{DraftNotes, Drafting};
pub use graveyard_play::{GraveyardLandPlay, GraveyardPlay};
pub use keywords::DEVOUR_MOST;
pub use keywords::SUSPECTED;
pub use keywords::{
    CASCADE, CounterKeyword, EPIC_LOCK, EntryKeyword, FADING_UPKEEP, GRAFT_MOVE, PROWESS_BONUS,
    RAVENOUS_COUNTERS, RAVENOUS_DRAW, RIOT, UNLEASH, UNLEASHED_CANT_BLOCK, VANISHING_SACRIFICE,
    VANISHING_UPKEEP, counter_keyword, devour_of, devours_that_many, entry_choice_of,
};
pub use keywords::{EARTHBEND_BECOMES, EARTHBEND_RETURN, SUSPECTED_KEYWORDS};
pub use keywords::{
    EMBALMED, ENCORE_SACRIFICE_IX, ETERNALIZED, GIVEN_MADNESS_CAST, GIVEN_MIRACLE_CAST,
    GRANTED_ENCORE_FOR_MANA_VALUE, GRANTED_ENCORE_IX, GraveyardCopy, HIDEAWAY_MOST, MADNESS_CAST,
    MODULAR_MOST, RENOWN_MOST, RETURN_EXCEPT_MOST, RIPPLE_MOST, SOULSHIFT_MOST, SUSPEND_CAST,
    SUSPEND_MOST, SUSPEND_UPKEEP, UNEARTH_EXILE_MOST,
};
pub use limit::Limit;
pub use modal::{ExtraModes, Modal, Mode, ModeCount, ModePicks};
use of_kind::OfKind;
pub use of_kind::{ActivationReduction, EachTurnAmong, EachTurnCast, EachTurnSays, OpeningHand};

/// What kind of ability this is ([CR 113.3](https://yawgatog.com/resources/magic-rules/#R1133)):
/// "There are four general categories of abilities": spell, activated, triggered and static.
/// Mana abilities ([CR 605](https://yawgatog.com/resources/magic-rules/#R605)) are activated
/// or triggered abilities with special rules, so they are a kind of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AbilityKind {
    Spell,
    Activated,
    Mana,
    Triggered,
    Static,
    /// A static ability that creates a replacement effect (CR 614).
    Replacement,
    /// A triggered mana ability on a permanent ([CR 605.1b](https://yawgatog.com/resources/magic-rules/#R6051b))
    /// or mana-multiplying replacement effect ([CR 106.12b](https://yawgatog.com/resources/magic-rules/#R10612b))
    /// that changes the mana produced when a permanent is tapped for mana.
    ManaChange,
}

/// When an ability may be activated or a spell cast.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Timing {
    /// Any time its controller has priority
    /// ([CR 117.1a](https://yawgatog.com/resources/magic-rules/#R1171a)): "A player may cast an
    /// instant spell any time they have priority."
    Instant,
    /// Only during its controller's main phase while the stack is empty
    /// ([CR 307.1](https://yawgatog.com/resources/magic-rules/#R3071)).
    Sorcery,
    /// A mana ability's "Activate only as an instant": only while its controller has
    /// priority, as an instant is cast ([CR 117.1a]): "A player may cast an instant spell
    /// any time they have priority." Not while a cost is paid, where any other mana ability
    /// may be activated ([CR 605.3a]): "A player may activate an activated mana ability
    /// whenever they have priority, whenever they are casting a spell or activating an
    /// ability that requires a mana payment".
    ///
    /// [CR 117.1a]: https://yawgatog.com/resources/magic-rules/#R1171a
    /// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
    AsInstant,
    /// "Activate only during your turn": while its controller is the active player.
    YourTurn,
    /// "Activate only during your upkeep", as forecast has it: in the upkeep step while its
    /// controller is the active player.
    YourUpkeep,
    /// A special action from the hand that may be taken only when its card could be cast,
    /// as suspend's ([CR 116.2f]): "A player can take this action any time they have
    /// priority, but only if they could begin to cast that card by putting it onto the
    /// stack." Effects that would prohibit casting the card count ([CR 702.62c]): "While
    /// determining if you could begin to cast a card with suspend, take into consideration any
    /// effects that would prohibit that card from being cast."
    ///
    /// [CR 116.2f]: https://yawgatog.com/resources/magic-rules/#R1162f
    /// [CR 702.62c]: https://yawgatog.com/resources/magic-rules/#R70262c
    AsCastable,
}

impl Timing {
    /// Whether a mana ability with this timing may be activated only while its controller has
    /// priority, so never while a cost is paid: "only as an instant" and "only as a sorcery"
    /// (see [CR 605.3a](https://yawgatog.com/resources/magic-rules/#R6053a)). The mana solver
    /// never plans with such an ability.
    #[inline]
    pub const fn needs_priority(self) -> bool {
        matches!(self, Timing::AsInstant | Timing::Sorcery)
    }
}

/// The most mana of one kind [`Ability::tap_for_mana`] makes.
const MOST_MANA: u8 = 5;

/// "Add [mana]" for every [`ManaSet`] of up to [`MOST_MANA`] mana, by amount less one and
/// then by its kinds. An ability holds its effect by reference, and a `const fn` cannot
/// make a reference to a value it builds from an argument, so [`Ability::tap_for_mana`]
/// points here instead.
static ADD_MANA: [[Effect; 64]; MOST_MANA as usize] = {
    let mut table = [[Effect::NOTHING; 64]; MOST_MANA as usize];
    let mut amount = 0;
    while amount < MOST_MANA {
        let mut colors = 0;
        while colors < 64 {
            table[amount as usize][colors as usize] = Effect::Mana(ManaGain::Choice {
                player: Players::You,
                mana: ManaSet {
                    colors,
                    amount: amount + 1,
                },
            });
            colors += 1;
        }
        amount += 1;
    }
    table
};

/// "Add [mana]", for the controller of the ability.
const fn add_mana(mana: ManaSet) -> &'static Effect {
    assert!(
        mana.amount >= 1 && mana.amount <= MOST_MANA && mana.colors < 64,
        "more mana than this builder makes: write the ability's effect out"
    );
    &ADD_MANA[mana.amount as usize - 1][mana.colors as usize]
}

/// The one term of every [`ManaSet`] [`ADD_MANA`] adds, in its order: the product
/// ([`Ability::product`]) of an ability [`Ability::mana`] makes, for the same reason.
static ONE_TERM: [[[Term; 1]; 64]; MOST_MANA as usize] = {
    let mut table = [[[Term::of_set(ManaSet::NONE)]; 64]; MOST_MANA as usize];
    let mut amount = 0;
    while amount < MOST_MANA {
        let mut colors = 0;
        while colors < 64 {
            table[amount as usize][colors as usize] = [Term::of_set(ManaSet {
                colors,
                amount: amount + 1,
            })];
            colors += 1;
        }
        amount += 1;
    }
    table
};

/// The most terms a mana ability's product has ([`Ability::mana_of`]).
const MOST_TERMS: usize = 6;

/// "Add [terms]", for the controller of a mana ability ([`Ability::mana_of`]), whose terms
/// the ability holds.
static ADD_PRODUCT: Effect = Effect::Mana(ManaGain::Product {
    player: Players::You,
});

/// What an ability takes or makes, which no ability does both of: a spell's, activated or
/// triggered ability's targets, or what a mana ability produces. A mana ability has no
/// targets ([CR 605.1a]): "it doesn't require a target". One field for both keeps the
/// ability's size a power of two.
///
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
#[derive(Clone, Copy, Debug)]
enum Interface {
    Targets(&'static [TargetSpec]),
    Modal(&'static Modal),
    /// Modes, and the part paid for each beyond the first ([`Ability::modal_escalating`]).
    Escalating(&'static Modal, &'static CostPart),
    /// Modes of which an opponent chooses one ([`Ability::opponent_chooses_mode`]).
    OpponentChooses(&'static Modal),
    /// A mana ability's terms, and the [`ManaSet`] that says the same where one does, which
    /// the mana solver reads of every source ([`Ability::produces`]).
    Product {
        terms: &'static [Term],
        set: ManaSet,
    },
}

/// One ability of a face: its interface as data, and what it does.
///
/// Its fields are private: an ability is made by the builder for its kind and the methods
/// that say more of it, each of which refuses, as the definition compiles, what its kind does
/// not have. So a static ability has no trigger and no targets, and what a mana ability
/// produces is what its effect adds.
///
/// Reprieve starts with [`Ability::spell`] and uses [`TargetSpec::spell`] to target
/// a spell. Its effect uses [`sequence`](crate::effect::build::sequence) to return
/// that spell to its owner's hand and then draw a card.
///
/// The engine scans a face's abilities for every decision it builds, so the size is kept a
/// power of two, which makes stepping through them a shift: at 120 bytes the rollout
/// benchmark counted 0.11% more instructions than at 128. The alignment is what rounds it
/// up to 128 bytes.
#[derive(Clone, Copy, Debug)]
#[repr(align(32))]
pub struct Ability {
    kind: AbilityKind,
    cost: Cost,
    timing: Timing,
    /// Its targets, or a mana ability's product ([`Interface`]).
    interface: Interface,
    /// How often an activated ability may be activated, beyond its timing ([`Limit`]).
    limit: Limit,
    body: Behavior,
    /// A static or replacement ability: its "as long as" or "while", read as often as the
    /// ability is. Triggered abilities: an intervening "if" clause, checked when the ability
    /// triggers and again as it resolves
    /// ([CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034)): "The ability triggers
    /// only if it is; otherwise it does nothing. If the ability triggers, it checks the
    /// stated condition again as it resolves." A condition that is part of the event
    /// is checked only when the ability triggers.
    condition: Option<&'static Condition>,
    /// What only one kind of ability has: a triggered ability's trigger, a static ability's
    /// continuous effect, a replacement ability's replacement, or a mana ability's terms.
    /// Each is held by reference: a [`Trigger`] names a filter and players, and a
    /// [`LayerSpec`] names objects and a condition. One field for them all keeps the
    /// ability's size a power of two.
    of_kind: OfKind,
    /// The rule the ability changes
    /// ([CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311)): a static ability
    /// all the time, as long as its [`condition`](Ability::condition) holds, and any other
    /// by its effect, for as long as that says. A game numbers the rule changes its cards
    /// name here, so one a body starts is named here too.
    rule: Option<&'static RuleChange>,
    /// The paragraph, condition and attack choice flags, packed to keep `Ability` at 128 bytes.
    flags: u16,
    /// The zones it works in: its kind's unless its card says otherwise ([`zones`]).
    zones: ZoneSet,
    designation: Designation,
}

const _: () = assert!(size_of::<Ability>() == 128);

const SHARES_PARAGRAPH: u16 = 1 << 0;
const CONDITION_AT_TRIGGER_ONLY: u16 = 1 << 1;
const ENLIST: u16 = 1 << 2;
const X_NOT_ZERO: u16 = 1 << 3;
const CANT_BE_COPIED: u16 = 1 << 4;
const X_FROM_COST: u16 = 1 << 5;
const AIMED_REDUCTION: u16 = 1 << 6;
const WHERE_X: u16 = 1 << 7;
const RECIPIENT_FIRST: u16 = 1 << 8;
/// Its effect data needs something to do anything ([`Ability::needs`]), settled as the effect
/// is given: the engine asks of every activated ability at every priority.
const NEEDY: u16 = 1 << 9;
/// Only the opponents of its object's controller activate it ([`Ability::opponents_only`]).
const OPPONENTS_ONLY: u16 = 1 << 10;
/// Any player activates it ([`Ability::any_player`]).
const ANY_PLAYER: u16 = 1 << 11;
/// Its copy exception applies only to an embalmed token ([`Ability::only_if_embalmed`]).
const EXCEPT_IF_EMBALMED: u16 = 1 << 12;
/// Only the player whose effect granted it activates it ([`Ability::only_granter`]).
const ONLY_GRANTER: u16 = 1 << 13;
/// Its effect outlasts its permanent until end of turn ([`Ability::lingering`]).
const LINGERS: u16 = 1 << 14;
/// Only the owner of its object activates it ([`Ability::owner_only`]).
const OWNER_ONLY: u16 = 1 << 15;
/// Of a triggered ability, it resolves even with all its targets illegal
/// ([`Ability::resolves_without_targets`]). The bit is [`OWNER_ONLY`]'s, which only an activated
/// ability has: the flags are full.
const RESOLVES_WITHOUT_TARGETS: u16 = OWNER_ONLY;

/// The builders: one for each kind of ability.
impl Ability {
    /// The ability with the bit `flag` of its flags set where `on`, and clear otherwise.
    const fn flagged(self, flag: u16, on: bool) -> Ability {
        Ability {
            flags: self.flags & !flag | if on { flag } else { 0 },
            ..self
        }
    }

    /// An ability of `kind` with nothing else said of it.
    const fn of(kind: AbilityKind) -> Ability {
        Ability {
            kind,
            cost: Cost::NONE,
            timing: Timing::Instant,
            interface: Interface::Targets(&[]),
            limit: Limit::None,
            body: Behavior::Data(&Effect::NOTHING),
            condition: None,
            of_kind: OfKind::None,
            rule: None,
            flags: 0,
            zones: zones::usual_zones(kind),
            designation: Designation::None,
        }
    }

    /// The spell ability of an instant or sorcery
    /// ([CR 113.3a](https://yawgatog.com/resources/magic-rules/#R1133a)): "Spell abilities
    /// are abilities that are followed as instructions while an instant or sorcery spell is
    /// resolving." Of an Aura spell, what it targets, with no effect
    /// ([CR 303.4a](https://yawgatog.com/resources/magic-rules/#R3034a)): "An Aura spell
    /// requires a target, which is defined by its enchant ability."
    pub const fn spell() -> Ability {
        Ability::of(AbilityKind::Spell)
    }

    /// An activated ability
    /// ([CR 602.1](https://yawgatog.com/resources/magic-rules/#R6021)): "Activated abilities
    /// have a cost and an effect. They are written as '[Cost]: [Effect.] [Activation
    /// instructions (if any).]'"
    pub const fn activated(cost: Cost) -> Ability {
        Ability {
            cost,
            ..Ability::of(AbilityKind::Activated)
        }
    }

    /// A loyalty ability, which adds or removes `n` loyalty counters as its cost
    /// ([CR 606.1](https://yawgatog.com/resources/magic-rules/#R6061)).
    pub const fn loyalty(n: i8) -> Ability {
        Ability::activated(Cost::loyalty(n))
    }

    /// A mana ability ([CR 605.1a](https://yawgatog.com/resources/magic-rules/#R6051a)): an
    /// activated ability that "could add mana to a player's mana pool when it resolves". Its
    /// effect is "Add [produces]", so what it is known to produce and what it adds agree.
    pub const fn mana(cost: Cost, produces: ManaSet) -> Ability {
        Ability {
            cost,
            interface: Interface::Product {
                terms: &ONE_TERM[produces.amount as usize - 1][produces.colors as usize],
                set: produces,
            },
            body: Behavior::Data(add_mana(produces)),
            ..Ability::of(AbilityKind::Mana)
        }
    }

    /// A mana ability whose product is up to [`MOST_TERMS`] terms, where one [`ManaSet`]
    /// cannot say it ([CR 106.3]): "A spell or ability that produces mana instructs a player
    /// to add that mana." "{1}, {T}: Add {W}{U}." is two terms of one mana, and "{2}, {T}: Add
    /// {B} for each Swamp you control." one term whose amount counts. Its effect is to add
    /// the terms ([`crate::ManaGain::Product`]). A product one [`ManaSet`] says is
    /// [`Ability::mana`]'s, so that each product has one form.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    pub const fn mana_of(cost: Cost, terms: &'static [Term]) -> Ability {
        assert!(
            !terms.is_empty() && terms.len() <= MOST_TERMS,
            "a mana ability's product is one to six terms"
        );
        assert!(
            terms.len() > 1 || terms[0].as_set().is_none(),
            "one term a `ManaSet` says: use `Ability::mana`"
        );
        let mut i = 0;
        while i < terms.len() {
            assert!(
                terms.len() == 1 || !matches!(terms[i].kinds, crate::mana::Kinds::DifferentColors),
                "mana of different colors is a product by itself"
            );
            if let crate::mana::Kinds::Fixed(bits) = terms[i].kinds {
                assert!(bits != 0 && bits < 64, "a term makes kinds of mana");
            }
            i += 1;
        }
        Ability {
            cost,
            interface: Interface::Product {
                terms,
                set: ManaSet::NONE,
            },
            body: Behavior::Data(&ADD_PRODUCT),
            ..Ability::of(AbilityKind::Mana)
        }
    }

    /// A mana ability with the cost {T}, such as the intrinsic ability of a basic land type
    /// ([CR 305.6](https://yawgatog.com/resources/magic-rules/#R3056)): "An object with the
    /// land card type and a basic land type has the intrinsic ability '{T}: Add [mana
    /// symbol],' even if the text box doesn't actually contain that text".
    pub const fn tap_for_mana(produces: ManaSet) -> Ability {
        Ability::mana(Cost::TAP, produces)
    }

    /// A triggered ability
    /// ([CR 603.1](https://yawgatog.com/resources/magic-rules/#R6031)): "Triggered abilities
    /// have a trigger condition and an effect."
    pub const fn triggered(trigger: &'static Trigger) -> Ability {
        Ability {
            of_kind: OfKind::Trigger(trigger),
            ..Ability::of(AbilityKind::Triggered)
        }
    }

    /// A static ability generating a continuous effect.
    ///
    /// # Panics
    ///
    /// As the definition compiles, if the effect says something only a resolving spell or
    /// ability has ([`LayerSpec::needs_a_resolution`]).
    pub const fn static_ability(layer: &'static LayerSpec) -> Ability {
        assert!(
            !layer.needs_a_resolution(),
            "a static ability has no targets, no X and no instruction before it"
        );
        Ability {
            of_kind: OfKind::Layer(layer),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// A static ability changing a rule (CR 613.11), all the time or
    /// [only if](Ability::only_if) a condition holds.
    pub const fn rule_change(rule: &'static RuleChange) -> Ability {
        Ability {
            rule: Some(rule),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// A static ability creating a replacement effect.
    pub const fn replacing(replacement: &'static Replacement) -> Ability {
        Ability {
            of_kind: OfKind::Replacement(replacement),
            ..Ability::of(AbilityKind::Replacement)
        }
    }

    /// A permanent's ability that changes the mana produced when a permanent is tapped for
    /// mana ([`ManaChange`], [CR 605.1b](https://yawgatog.com/resources/magic-rules/#R6051b)).
    /// Never uses the stack and is never offered as a choice at priority. "If this creature is
    /// tapped" is its [`Ability::only_if`], and what it does after it adds its mana is its
    /// [`Ability::effect`] ([`Ability::after_added_mana`]).
    pub const fn mana_change(change: &'static ManaChange) -> Ability {
        Ability {
            of_kind: OfKind::ManaChange(change),
            ..Ability::of(AbilityKind::ManaChange)
        }
    }
}

/// What more a card says of an ability. Each method refuses, as the definition compiles, an
/// ability of a kind that does not have what it says.
impl Ability {
    /// Whether this goes on the stack and resolves: a spell, activated or triggered ability
    /// ([CR 113.3](https://yawgatog.com/resources/magic-rules/#R1133)).
    const fn resolves(&self) -> bool {
        matches!(
            self.kind,
            AbilityKind::Spell | AbilityKind::Activated | AbilityKind::Triggered
        )
    }

    /// Its targets, one [`TargetSpec`] for each instance of the word "target"
    /// ([CR 115.1](https://yawgatog.com/resources/magic-rules/#R1151)). A mana ability has
    /// none (CR 605.1a), and neither has a static ability, which is never on the stack.
    #[must_use]
    pub const fn targeting(self, targets: &'static [TargetSpec]) -> Ability {
        assert!(
            self.modes().is_none(),
            "a modal spell's targets belong to its modes"
        );
        assert!(
            self.resolves(),
            "only a spell, activated or triggered ability has targets"
        );
        Ability {
            interface: Interface::Targets(targets),
            ..self
        }
    }

    /// Its one target: [`Ability::targeting`] with one spec, as
    /// `.target(&TargetSpec::creature())`.
    #[must_use]
    pub const fn target(self, target: &'static TargetSpec) -> Ability {
        self.targeting(std::slice::from_ref(target))
    }

    /// What it does as it resolves, as effect data. Of a replacement ability, what happens
    /// instead of the event it replaces. A rule change the effect starts
    /// ([`Effect::ChangeRule`]) becomes the ability's ([`Ability::rule`]).
    #[must_use]
    pub const fn effect(self, effect: &'static Effect) -> Ability {
        assert!(
            self.modes().is_none() || matches!(self.kind, AbilityKind::Triggered),
            "the effects of a modal spell or activated ability belong to its modes"
        );
        assert!(
            self.carries_effect(),
            "a static ability has no effect, and a mana ability's is what it produces"
        );
        // The rule change its effect starts is the one the game numbers for it.
        let rule = match effect.starts() {
            Some(rule) => Some(rule),
            None => self.rule,
        };
        let needy = match effect.needs() {
            Some(objects) => !objects.needs_a_resolution(),
            None => false,
        };
        Ability {
            body: Behavior::Data(effect),
            rule,
            ..self
        }
        .flagged(NEEDY, needy)
    }

    /// What it does as it resolves, as a Rust body, where the vocabulary cannot say it: the
    /// engine's `custom_body` of the card file's type, whose registration says what data says
    /// of itself ([`Says`]).
    #[must_use]
    pub const fn custom(self, body: Behavior) -> Ability {
        assert!(
            !matches!(self.kind, AbilityKind::Static),
            "a static ability has no effect to carry out"
        );
        assert!(
            matches!(body, Behavior::Custom(_)),
            "effect data is given with `effect`"
        );
        Ability { body, ..self }
    }

    /// Declares that its card's rules text says it in the paragraph of the ability before it
    /// in the face's list, as "Whenever this creature enters or attacks" says an enters
    /// trigger and an attacks trigger.
    #[must_use]
    pub const fn in_paragraph_before(self) -> Ability {
        Ability {
            flags: self.flags | SHARES_PARAGRAPH,
            ..self
        }
    }

    /// The ability without the marks that change only its text, to compare what two
    /// definitions do.
    #[must_use]
    pub const fn without_wording(self) -> Ability {
        Ability {
            flags: self.flags & !(WHERE_X | RECIPIENT_FIRST),
            ..self
        }
    }

    /// Declares that its card's rules text calls this ability's amount X and says what X is
    /// after it, as "loses X life, where X is ..." does, where the same amount could be worded
    /// "equal to ..." or "for each ...". Changes the text only.
    #[must_use]
    pub const fn where_x(self) -> Ability {
        self.flagged(WHERE_X, true)
    }

    /// Declares that its card's rules text names what is dealt damage before the amount, as
    /// "deals damage to target creature equal to ..." does, where other cards say "deals
    /// damage equal to ... to target creature". Changes the text only.
    #[must_use]
    pub const fn recipient_first(self) -> Ability {
        self.flagged(RECIPIENT_FIRST, true)
    }

    /// A triggered ability's intervening "if" (CR 603.4), the "as long as" of a static ability
    /// that changes a rule or of a replacement effect, an activated or mana ability's
    /// "Activate only if" (see CR 602.5), as Mox Opal's metalcraft, or an opening hand action's
    /// condition. A
    /// static ability generating a continuous effect says its own in its [`LayerSpec`].
    #[must_use]
    pub const fn only_if(self, condition: &'static Condition) -> Ability {
        assert!(
            matches!(
                self.kind,
                AbilityKind::Triggered
                    | AbilityKind::Replacement
                    | AbilityKind::Mana
                    | AbilityKind::ManaChange
                    | AbilityKind::Activated
            ) || matches!(self.kind, AbilityKind::Static) && self.rule.is_some()
                || self.is_split_second()
                || self.acts_from_opening_hand()
                || self.self_cast_zone().is_some()
                || self.self_play_zone().is_some(),
            "only a triggered, activated or mana ability, a rule change, a replacement or a \
             permission to play its own card has a condition"
        );
        Ability {
            condition: Some(condition),
            flags: self.flags & !CONDITION_AT_TRIGGER_ONLY,
            ..self
        }
    }

    /// Adds a "while" condition to the trigger event. The condition is checked when the
    /// event happens ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)):
    /// "Whenever a game event or game state matches a triggered ability's trigger event,
    /// that ability automatically triggers."
    ///
    /// # Panics
    ///
    /// If the ability has no trigger.
    #[must_use]
    pub const fn triggers_while(self, condition: &'static Condition) -> Ability {
        assert!(matches!(self.kind, AbilityKind::Triggered));
        Ability {
            condition: Some(condition),
            flags: self.flags | CONDITION_AT_TRIGGER_ONLY,
            ..self
        }
    }

    /// The rule its effect changes for a while (CR 613.11), as "Until your next turn, your
    /// opponents can cast spells only any time they could cast a sorcery." A static ability
    /// that changes one is a [`Ability::rule_change`].
    #[must_use]
    pub const fn starting(self, rule: &'static RuleChange) -> Ability {
        assert!(
            self.resolves(),
            "only an ability that resolves starts a rule change: a static one is `rule_change`"
        );
        Ability {
            rule: Some(rule),
            ..self
        }
    }

    /// "Activate only as a sorcery"
    /// ([CR 602.5d](https://yawgatog.com/resources/magic-rules/#R6025d)): "Activated
    /// abilities that read 'Activate only as a sorcery' mean the player must follow the
    /// timing rules for casting a sorcery spell". A mana ability may say it too: it still
    /// resolves at once, without the stack (see CR 605.3a), but only then.
    #[must_use]
    pub const fn as_a_sorcery(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated | AbilityKind::Mana),
            "only an activated ability is activated as a sorcery"
        );
        Ability {
            timing: Timing::Sorcery,
            ..self
        }
    }

    /// "Activate only during your turn" ([`Timing::YourTurn`]).
    #[must_use]
    pub const fn during_your_turn(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated),
            "only an activated ability has an activation turn restriction"
        );
        Ability {
            timing: Timing::YourTurn,
            ..self
        }
    }

    /// "Activate only during your upkeep" ([`Timing::YourUpkeep`]).
    #[must_use]
    pub const fn during_your_upkeep(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated),
            "only an activated ability has an activation step restriction"
        );
        Ability {
            timing: Timing::YourUpkeep,
            ..self
        }
    }

    /// "Only your opponents may activate this ability" ([CR 602.2]): "Only an object's controller
    /// (or its owner, if it doesn't have a controller) can activate its activated ability unless
    /// the object specifically says otherwise." "You" is the permanent's controller, who then
    /// can't activate it. The opponent who does controls the ability, and any timing it states is
    /// that opponent's. Detention Vortex.
    ///
    /// [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
    #[must_use]
    pub const fn opponents_only(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated),
            "only an activated ability says who may activate it"
        );
        Ability {
            flags: self.flags | OPPONENTS_ONLY,
            ..self
        }
    }

    /// "Only this creature's owner may activate this ability" ([CR 602.2]): "Only an object's
    /// controller (or its owner, if it doesn't have a controller) can activate its activated
    /// ability unless the object specifically says otherwise." A player who controls another
    /// player's permanent can't activate it, and its owner can, controlling the ability.
    /// Personal Incarnation.
    ///
    /// [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
    #[must_use]
    pub const fn owner_only(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated),
            "only an activated ability says who may activate it"
        );
        Ability {
            flags: self.flags | OWNER_ONLY,
            ..self
        }
    }

    /// "X can't be 0", of a spell with {X} in its mana cost (Mind Grind) or of an activated
    /// ability with {X} in its cost: the player announces an X of
    /// 1 or more ([CR 107.3a]): "If a spell or activated ability has a mana cost, alternative
    /// cost, additional cost, and/or activation cost with an {X}, [-X], or X in it, and the value
    /// of X isn't defined by the text of that spell or ability, the controller of that spell or
    /// ability chooses and announces the value of X as part of casting the spell or activating
    /// the ability." "Waterbend {X}: ... X can't be 0." says it (Katara, Water Tribe's Hope). So
    /// does a cost that removes "one or more" counters from its permanent rather than any number of
    /// them ([`crate::CostPart::remove_any_number`]), as Simic Manipulator's does.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    #[must_use]
    pub const fn x_not_zero(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Spell)
                || matches!(self.kind, AbilityKind::Activated | AbilityKind::Mana)
                    && self.cost.may_refuse_zero(),
            "only a spell, or an activated ability whose cost has {{X}}, removes a number of \
             counters, or takes exactly X objects or counters, says X can't be 0"
        );
        Ability {
            flags: self.flags | X_NOT_ZERO,
            ..self
        }
    }

    /// The creature its cost sacrifices settles the ability's X: "Sacrifice a creature you control
    /// with mana value X other than Sidisi: Return target creature card with mana value X plus 1
    /// from your graveyard to the battlefield." (Sidisi, Regent of the Mire). No {X} asks for a
    /// number, so the player announces X by choosing the creature ([CR 107.3a]): "the controller
    /// of that spell or ability chooses and announces the value of X as part of casting the
    /// spell or activating the ability." That is before the targets, and the creature is
    /// sacrificed after them, as the cost is paid ([CR 602.2b]): "The remainder of the process
    /// for activating an ability is identical to the process for casting a spell listed in rules
    /// 601.2b–i." The cost has one part that sacrifices one permanent, whose filter says "with
    /// [characteristic] X" ([`crate::Filter::equal_to_x`]), and no mana. A cost that discards the
    /// card may have one {X} in its mana, which is then that X: "{X}, Discard a card with mana value
    /// X" (Knollspine Invocation). So may one that exiles the card from its controller's graveyard:
    /// "{X}, {T}, Exile an artifact card with mana value X from your graveyard" (Osgir, the
    /// Reconstructor), or one that chooses a card in exile ([`crate::CostPart::choose_exiled_x`]).
    ///
    /// Of a spell ability, the part is in the face's additional cost, as in "As an additional
    /// cost to cast this spell, sacrifice an artifact or creature with mana value X." (Nahiri's
    /// Sacrifice), and the spell has mana in its cost but no {X}.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    /// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
    #[must_use]
    pub const fn x_from_cost(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Activated | AbilityKind::Spell),
            "only an activated ability or a spell has an X that its cost settles"
        );
        Ability {
            flags: self.flags | X_FROM_COST,
            ..self
        }
    }

    /// "This ability can't be copied", of an activated or triggered ability, and "This spell can't
    /// be copied", of a spell's ability: an effect that copies
    /// it makes no copy ([CR 101.2]): "When a rule or effect allows or directs something to
    /// happen, and another effect states that it can't happen, the “can't” effect takes
    /// precedence." It is still a legal target of an effect that copies abilities or spells. The
    /// card with such a spell can be copied in any other zone. Gogo, Master of Mimicry, and
    /// Display of Power.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    #[must_use]
    pub const fn cant_be_copied(self) -> Ability {
        assert!(
            matches!(
                self.kind,
                AbilityKind::Activated | AbilityKind::Triggered | AbilityKind::Spell
            ),
            "only a spell, an activated or a triggered ability is on the stack, where it is copied"
        );
        Ability {
            flags: self.flags | CANT_BE_COPIED,
            ..self
        }
    }

    /// This ability without [`Ability::cant_be_copied`].
    #[must_use]
    pub const fn copyable(self) -> Ability {
        Ability {
            flags: self.flags & !CANT_BE_COPIED,
            ..self
        }
    }

    /// "Activate only as an instant", of a mana ability ([`Timing::AsInstant`]).
    #[must_use]
    pub const fn as_an_instant(self) -> Ability {
        assert!(
            matches!(self.kind, AbilityKind::Mana),
            "only a mana ability says it is activated as an instant"
        );
        Ability {
            timing: Timing::AsInstant,
            ..self
        }
    }
}

#[cfg(test)]
mod tests;
