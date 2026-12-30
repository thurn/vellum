//! Keywords whose permanent makes a choice as it enters, or as its enters trigger resolves:
//! devour, amplify, tribute, exploit, riot and unleash, and ravenous, whose counters read the X its spell was
//! cast with. Fabricate names the Servo token, which this
//! crate cannot see, so its builder is `fabricate` in `vellum_card_shared`'s `tokens`.

use crate::Amount;
use crate::characteristics::Types;
use crate::continuous::{EntryAction, Governed, Replacement, Rewrite, RuleChange, When};
use crate::counter::CounterKind;
use crate::effect::{Comparison, Condition, Effect, KeywordEffect, Objects, Players};
use crate::filter::Filter;
use crate::trigger::Trigger;

use crate::ability::Ability;

/// The largest N of devour: no printed card's is above 3.
pub const DEVOUR_MOST: u8 = 10;

const ENTRIES: usize = DEVOUR_MOST as usize + 1;

/// The creatures plain devour sacrifices.
static CREATURES: Filter = Filter::Types(Types::CREATURE);

/// Plain devour's replacements, by N (CR 702.82a).
pub(crate) static DEVOUR: [Replacement; ENTRIES] = {
    let mut replacements = [Replacement::NONE; ENTRIES];
    let mut n: u8 = 0;
    while n <= DEVOUR_MOST {
        replacements[n as usize] = Replacement::devour(n, &CREATURES);
        n += 1;
    }
    replacements
};

/// Amplify's replacements, by N (CR 702.38a). N runs to [`DEVOUR_MOST`] as devour's does; no
/// printed card's is above 3.
pub(crate) static AMPLIFY: [Replacement; ENTRIES] = {
    let mut replacements = [Replacement::NONE; ENTRIES];
    let mut n: u8 = 0;
    while n <= DEVOUR_MOST {
        replacements[n as usize] = Replacement::amplify(n);
        n += 1;
    }
    replacements
};

/// Tribute's replacements, by N (CR 702.104a). N runs to [`DEVOUR_MOST`]; no printed card's is
/// above 6.
pub(crate) static TRIBUTE: [Replacement; ENTRIES] = {
    let mut replacements = [Replacement::NONE; ENTRIES];
    let mut n: u8 = 0;
    while n <= DEVOUR_MOST {
        replacements[n as usize] = Replacement::tribute(n);
        n += 1;
    }
    replacements
};

/// Riot's replacement (CR 702.136a).
pub static RIOT: Replacement = Replacement::riot();

/// Unleash's replacement (CR 702.98a).
pub static UNLEASH: Replacement = Replacement::unleash();

/// Unleash's "This permanent can't block as long as it has a +1/+1 counter on it"
/// (CR 702.98a).
pub static UNLEASHED_CANT_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(Objects::This),
    when: When::Never,
};

/// Unleash's "as long as it has a +1/+1 counter on it" (CR 702.98a).
static HAS_PLUS_ONE: Condition = Condition::Is(
    Objects::This,
    Filter::WithCounter(Some(CounterKind::PlusOne)),
);

/// Ravenous's "This permanent enters with X +1/+1 counters on it" (CR 702.156a).
pub static RAVENOUS_COUNTERS: Replacement =
    Replacement::enters_with_counters(CounterKind::PlusOne, &Amount::X);

/// Ravenous's "if X is 5 or more" (CR 702.156a), the X its spell was cast with (see
/// CR 107.3m).
static X_FIVE_OR_MORE: Condition =
    Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5));

/// Ravenous's "draw a card" (CR 702.156a).
pub static RAVENOUS_DRAW: Effect = crate::effect::build::draw(Players::You, 1);

/// Exploit's effect (CR 702.110a).
pub(crate) static EXPLOIT: Effect = Effect::Keyword(&KeywordEffect::Exploit);

impl Ability {
    /// Devour N ([CR 702.82a]): "Devour is a static ability. “Devour N” means “As this object
    /// enters, you may sacrifice any number of creatures. This permanent enters with N +1/+1
    /// counters on it for each creature sacrificed this way.”"
    /// Mycoloth, Skullmulcher and Hellkite Hatchling have it. N runs from 0 to
    /// [`DEVOUR_MOST`]; a larger N fails to build.
    ///
    /// [CR 702.82a]: https://yawgatog.com/resources/magic-rules/#R70282a
    pub const fn devour(n: u8) -> Ability {
        assert!(n <= DEVOUR_MOST, "devour runs from 0 to 10");
        Ability::replacing(&DEVOUR[n as usize])
    }

    /// Devour [quality] N ([CR 702.82c]): "Devour [quality] is a variant of devour. “Devour
    /// [quality] N” means “As this object enters, you may sacrifice any number of [quality]
    /// permanents. This permanent enters with N +1/+1 counters on it for each permanent
    /// sacrificed this way.”" A `const fn` cannot make a static from its arguments, so the card
    /// keeps its [`Replacement::devour`] in a static of its own. Caprichrome has devour
    /// artifact 1 and Feasting Hobbit devour Food 3.
    ///
    /// [CR 702.82c]: https://yawgatog.com/resources/magic-rules/#R70282c
    pub const fn devour_filtered(replacement: &'static Replacement) -> Ability {
        assert!(
            matches!(
                replacement.rewrite,
                Rewrite::ForEach {
                    action: EntryAction::Sacrifice,
                    ..
                }
            ),
            "devour_filtered takes a Replacement::devour"
        );
        Ability::replacing(replacement)
    }

    /// Amplify N ([CR 702.38a]): "Amplify is a static ability. “Amplify N” means “As this
    /// object enters, reveal any number of cards from your hand that share a creature type with
    /// it. This permanent enters with N +1/+1 counters on it for each card revealed this way.
    /// You can't reveal this card or any other cards that are entering the battlefield at the
    /// same time as this card.”" Aven Warhawk, Kilnmouth Dragon and Canopy Crawler have it. N
    /// runs from 0 to [`DEVOUR_MOST`]; a larger N fails to build.
    ///
    /// [CR 702.38a]: https://yawgatog.com/resources/magic-rules/#R70238a
    pub const fn amplify(n: u8) -> Ability {
        assert!(n <= DEVOUR_MOST, "amplify runs from 0 to 10");
        Ability::replacing(&AMPLIFY[n as usize])
    }

    /// Tribute N ([CR 702.104a]): "Tribute is a static ability that functions as the creature
    /// with tribute is entering the battlefield. “Tribute N” means “As this creature enters,
    /// choose an opponent. That player may put an additional N +1/+1 counters on it as it
    /// enters.”" Its trigger asks [`Condition::TributeNotPaid`]. Thunder Brute, Nessian
    /// Demolok and Oracle of Bones have it. N runs from 0 to [`DEVOUR_MOST`]; a larger N fails
    /// to build.
    ///
    /// [CR 702.104a]: https://yawgatog.com/resources/magic-rules/#R702104a
    pub const fn tribute(n: u8) -> Ability {
        assert!(n <= DEVOUR_MOST, "tribute runs from 0 to 10");
        Ability::replacing(&TRIBUTE[n as usize])
    }

    /// Riot ([CR 702.136a]): "Riot is a static ability. “Riot” means “You may have this
    /// permanent enter with an additional +1/+1 counter on it. If you don't, it gains
    /// haste.”" Ghor-Clan Wrecker, Burning-Tree Vandal and Zhur-Taa Goblin have it.
    ///
    /// [CR 702.136a]: https://yawgatog.com/resources/magic-rules/#R702136a
    pub const fn riot() -> Ability {
        Ability::replacing(&RIOT)
    }

    /// Unleash ([CR 702.98a]): "Unleash is a keyword that represents two static abilities.
    /// “Unleash” means “You may have this permanent enter with an additional +1/+1 counter on
    /// it” and “This permanent can't block as long as it has a +1/+1 counter on it.”" Both
    /// abilities, which a face spreads into its list: `Ability::UNLEASH[0],
    /// Ability::UNLEASH[1]`. Dead Reveler, Rakdos Cackler and Gore-House Chainwalker have it.
    ///
    /// [CR 702.98a]: https://yawgatog.com/resources/magic-rules/#R70298a
    pub const UNLEASH: [Ability; 2] = [
        Ability::replacing(&UNLEASH),
        Ability::rule_change(&UNLEASHED_CANT_BLOCK).only_if(&HAS_PLUS_ONE),
    ];

    /// Ravenous ([CR 702.156a]): "Ravenous is a keyword found on some creature cards with {X}
    /// in their mana cost. Ravenous represents both a replacement effect and a triggered
    /// ability. “Ravenous” means “This permanent enters with X +1/+1 counters on it” and “When
    /// this permanent enters, if X is 5 or more, draw a card.”" Both abilities, which a face
    /// spreads into its list: `Ability::RAVENOUS[0], Ability::RAVENOUS[1]`. X is the X of the
    /// spell that became the permanent, and zero for one that was not cast or that entered as
    /// a copy (see CR 107.3m). Jacked Rabbit, Tyrranax Rex and Sabertooth Mauler have it.
    ///
    /// [CR 702.156a]: https://yawgatog.com/resources/magic-rules/#R702156a
    pub const RAVENOUS: [Ability; 2] = [
        Ability::replacing(&RAVENOUS_COUNTERS),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&X_FIVE_OR_MORE)
            .effect(&RAVENOUS_DRAW),
    ];

    /// Exploit ([CR 702.110a]): "Exploit is a triggered ability. “Exploit” means “When this
    /// creature enters, you may sacrifice a creature.”" Sidisi, Undead Vizier and Silumgar
    /// Butcher have it; their "when [this] exploits a creature" abilities follow it.
    ///
    /// [CR 702.110a]: https://yawgatog.com/resources/magic-rules/#R702110a
    pub const fn exploit() -> Ability {
        Ability::triggered(&Trigger::ENTERS).effect(&EXPLOIT)
    }
}

/// The N and the filter of a devour replacement, if `replacement` is one.
pub const fn devour_of(replacement: &Replacement) -> Option<(u8, &'static Filter)> {
    if let Rewrite::ForEach {
        action: EntryAction::Sacrifice,
        per,
        filter,
    } = replacement.rewrite
    {
        Some((per, filter))
    } else {
        None
    }
}

/// The filter of a "devour X, where X is the number of creatures devoured this way" replacement
/// ([`Replacement::devour_that_many`]), if `replacement` is one.
pub const fn devours_that_many(replacement: &Replacement) -> Option<&'static Filter> {
    if let Rewrite::ForEach {
        action: EntryAction::SacrificeForThatMany,
        per: 1,
        filter,
    } = replacement.rewrite
    {
        Some(filter)
    } else {
        None
    }
}

/// The keyword of an amplify or tribute replacement, if `replacement` is one, with its N.
pub const fn entry_choice_of(replacement: &Replacement) -> Option<(EntryKeyword, u8)> {
    if let Rewrite::ForEach {
        action: EntryAction::RevealFromHand,
        per,
        filter: Filter::SharesCreatureTypeWithThis,
    } = replacement.rewrite
    {
        Some((EntryKeyword::Amplify, per))
    } else if let Rewrite::Tribute(n) = replacement.rewrite {
        Some((EntryKeyword::Tribute, n))
    } else {
        None
    }
}

/// A numbered keyword whose permanent chooses as it enters ([`entry_choice_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKeyword {
    Amplify,
    Tribute,
}
