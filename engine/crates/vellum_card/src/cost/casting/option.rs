//! [`CastingOption`]: the alternative and additional costs a face prints, and what each one
//! is.

use crate::Ability;
use crate::CounterKind;
use crate::cost::{Cost, CostPart};
use crate::ids::Zone;
use crate::index::{AbilityIx, ExceptIx};
use crate::mana::ManaCost;

use super::{CastingKind, CostKeyword, ReducingKeyword, RewritingKeyword};

/// An alternative or additional cost printed on a face, which its caster may choose to pay as
/// they cast it ([CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CastingOption {
    /// [CR 702.33a](https://yawgatog.com/resources/magic-rules/#R70233a): "'Kicker [cost]'
    /// means 'You may pay an additional [cost] as you cast this spell.'" The cost is `cost`
    /// and `parts`, as Vicious Offering's "Kicker--Sacrifice a creature." `min_x` is the
    /// least X a kicker of {X} allows, 1 for "X can't be 0".
    Kicker {
        cost: ManaCost,
        min_x: u8,
        parts: &'static [CostPart],
    },
    /// [CR 702.175a](https://yawgatog.com/resources/magic-rules/#R702175a): "'Offspring
    /// [cost]' means 'You may pay an additional [cost] as you cast this spell'".
    Offspring(ManaCost),
    /// [CR 702.176a](https://yawgatog.com/resources/magic-rules/#R702176a): "'Impending
    /// N--[cost]' means 'You may choose to pay [cost] rather than pay this spell's mana
    /// cost,' 'If you chose to pay this permanent's impending cost, it enters with N time
    /// counters on it,'".
    Impending { cost: ManaCost, counters: u8 },
    /// Pay this alternative cost to add the land target and awaken it after the ordinary
    /// instructions (see CR 702.113a–b).
    Awaken { cost: ManaCost, counters: u8 },
    /// A cost paid rather than the mana cost that changes the spell's text: overload or cleave
    /// ([`RewritingKeyword`]). The changed text is the face's spell ability at index `ability`,
    /// which the face lists after its own.
    Rewritten {
        keyword: RewritingKeyword,
        cost: ManaCost,
        ability: AbilityIx,
    },
    /// [CR 702.74a](https://yawgatog.com/resources/magic-rules/#R70274a): "Evoke [cost]" means
    /// "You may cast this card by paying [cost] rather than paying its mana cost" and "When
    /// this permanent enters, if its evoke cost was paid, its controller sacrifices it." The
    /// cost is `cost` and `parts`, as Subtlety's "Evoke--Exile a blue card from your hand."
    /// The face lists [`Ability::evoke`](crate::Ability::evoke) too.
    Evoke {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// An alternative cost no keyword names
    /// ([CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)): "Some spells have
    /// alternative costs. An alternative cost is a cost listed in a spell's text, or applied
    /// to it from another effect, that its controller may pay rather than paying the spell's
    /// mana cost." The cost is `cost` and `parts`, as Force of Will's "You may pay 1 life and
    /// exile a blue card from your hand rather than pay this spell's mana cost."
    Alternative {
        condition: Option<&'static crate::Condition>,
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// An alternative cost that also grants flash to a cast using it ([CR 601.3c]).
    AlternativeAsInstant {
        condition: Option<&'static crate::Condition>,
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// An alternative cost of mana that only mana from a permanent of the subtype `from` pays:
    /// "You may pay {R}{G} rather than pay this spell's mana cost. Spend only mana produced by
    /// Treasures to cast it this way." The permanent is judged as it makes the mana, which it
    /// may be sacrificed for ([CR 106.3]): "If mana is produced by an ability, the source of that
    /// mana is the source of that ability". What is added to the cost, such as a tax, is part of
    /// casting the spell and is paid with that mana too. Kept only in a game with such a card
    /// (`vellum_kernel`'s `Capability::MarksMana`). Security Rhox.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    AlternativeFrom {
        cost: ManaCost,
        from: crate::Subtype,
    },
    /// Escape ([CR 702.138a]): "Escape represents a static ability that functions while the
    /// card with escape is in a player's graveyard. 'Escape [cost]' means 'You may cast this
    /// card from your graveyard by paying [cost] rather than paying its mana cost.'" A face
    /// lists its printed escape cost here, with [`crate::Ability::escape`] for the keyword
    /// ability. For escape granted by an effect, [`Castings::ESCAPE`] selects the face's
    /// mana cost and [`ESCAPE_EXILES`].
    ///
    /// [CR 702.138a]: https://yawgatog.com/resources/magic-rules/#R702138a
    Escape {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// Mutate ([CR 702.140a]): "'Mutate [cost]' means 'You may pay [cost] rather than pay this
    /// spell's mana cost. If you do, it becomes a mutating creature spell and targets a
    /// non-Human creature with the same owner as this spell.'" The mutating creature spell's target and what it does as it resolves are the
    /// face's spell ability at index `ability` ([`crate::Effect::Mutate`]), which the face
    /// lists after its own and which only a spell cast for its mutate cost has.
    ///
    /// [CR 702.140a]: https://yawgatog.com/resources/magic-rules/#R702140a
    Mutate { cost: ManaCost, ability: AbilityIx },
    /// Morph ([CR 702.37a]): "You may cast this card as a 2/2 face-down creature with
    /// no text, no name, no subtypes, and no mana cost by paying {3} rather than paying
    /// its mana cost." The listed cost turns the permanent face up (see CR 702.37e).
    ///
    /// [CR 702.37a]: https://yawgatog.com/resources/magic-rules/#R70237a
    Morph(Cost),
    /// Choose both halves of a split card when casting it from hand.
    Fuse,
    /// Prototype ([CR 702.160a]): "A player who casts a spell with prototype can choose to
    /// cast that card 'prototyped.' If they do, the alternative set of its power, toughness,
    /// and mana cost characteristics are used." The face lists it with that set, and the
    /// definition supplies the face it makes ([`crate::Face::prototyped`]) after the printed
    /// one, at [`crate::FaceIx::PROTOTYPE`]. A prototyped spell is cast as that face with
    /// this option chosen, so it is not an alternative cost (see [CR 719.3]) and adds none.
    ///
    /// [CR 702.160a]: https://yawgatog.com/resources/magic-rules/#R702160a
    /// [CR 719.3]: https://yawgatog.com/resources/magic-rules/#R7193
    Prototype {
        cost: ManaCost,
        power: i8,
        toughness: i8,
    },
    /// Dash ([CR 702.109a]): "You may cast this card by paying [cost] rather than its
    /// mana cost". The face lists [`crate::Ability::dash`] for the permanent's haste.
    ///
    /// [CR 702.109a]: https://yawgatog.com/resources/magic-rules/#R702109a
    Dash(ManaCost),
    /// Warp ([CR 702.185a]): "You may cast this card from your hand by paying [cost]
    /// rather than its mana cost". The paid option supplies the delayed ability. The cost is
    /// `cost` and `parts`, as Timeline Culler's "Warp--{B}, Pay 2 life"; a cost of mana alone is
    /// [`CastingOption::warp`]. A card that may also be cast from its owner's graveyard this way
    /// lists the permission of [`crate::Ability::cast_self_using`].
    ///
    /// [CR 702.185a]: https://yawgatog.com/resources/magic-rules/#R702185a
    Warp {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// Miracle ([CR 702.94a]): "'Miracle [cost]' means 'You may reveal this card from your
    /// hand as you draw it if it's the first card you've drawn this turn. When you reveal this
    /// card this way, you may cast it by paying [cost] rather than its mana cost.'" Priority
    /// never offers it: only the linked trigger's cast does. The face lists
    /// [`crate::Ability::miracle`] for that trigger.
    ///
    /// [CR 702.94a]: https://yawgatog.com/resources/magic-rules/#R70294a
    Miracle(ManaCost),
    /// Flashback printed on a face ([CR 702.34a]): "'Flashback [cost]' means 'You may cast
    /// this card from your graveyard if the resulting spell is an instant or sorcery spell by
    /// paying [cost] rather than paying its mana cost' and 'If the flashback cost was paid,
    /// exile this card instead of putting it anywhere else any time it would leave the
    /// stack.'" The cost is `cost` and `parts`, as Dread Return's "Flashback--Sacrifice three
    /// creatures" or Faithless Looting's "Flashback {2}{R}". Flashback an effect grants
    /// for the card's mana cost is a casting permission instead
    /// ([`crate::Effect::GainGraveyardCast`]).
    ///
    /// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
    Flashback {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// Flashback printed on a face with a lower bound on X (see CR 702.34a, CR 107.3a), as
    /// Light Up the Night's "Flashback—{3}{R}, Remove X loyalty counters from among planeswalkers
    /// you control. If you cast this spell this way, X can't be 0."
    FlashbackMinX {
        cost: ManaCost,
        min_x: u8,
        parts: &'static [CostPart],
    },
    /// Replicate ([CR 702.56a]): "'Replicate [cost]' means 'As an additional cost to cast
    /// this spell, you may pay [cost] any number of times' and 'When you cast this spell, if
    /// a replicate cost was paid for it, copy it for each time its replicate cost was paid. If
    /// the spell has any targets, you may choose new targets for any of the copies.'" The face
    /// lists [`crate::Ability::replicate`] for the cast trigger.
    ///
    /// The cost is mana, `cost`, with no `parts`, or one payment of the caster's counters in
    /// `parts` with no mana: "Replicate—Pay {E}{E}{E}". Either is what one payment costs, so
    /// casting pays it as many times as the caster announced, never once for the option.
    ///
    /// [CR 702.56a]: https://yawgatog.com/resources/magic-rules/#R70256a
    Replicate {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// Madness ([CR 702.35a](https://yawgatog.com/resources/magic-rules/#R70235a)): "'Madness [cost]' means 'If a player
    /// would discard this card, that player discards it, but exiles it instead of putting it
    /// into their graveyard' and 'When this card is exiled this way, its owner may cast it by
    /// paying [cost] rather than paying its mana cost." Castable only through the madness
    /// trigger. Fiery Temper and Arrogant Wurm have it.
    Madness(ManaCost),
    /// Foretell ([CR 702.143a](https://yawgatog.com/resources/magic-rules/#R702143a)): "They may cast that card after the current
    /// turn has ended by paying any foretell cost it has rather than paying that spell's mana
    /// cost." Castable only under a foretold permission. Kaya's Onslaught and Behold the
    /// Multiverse have it.
    Foretell(ManaCost),
    /// Blitz ([CR 702.152a](https://yawgatog.com/resources/magic-rules/#R702152a)): "'Blitz [cost]' means 'You may cast this
    /// card by paying [cost] rather than its mana cost,'". The cost is `cost` and `parts`, as
    /// Tenacious Underdog's "Blitz--{2}{B}{B}, Pay 2 life" and Jaxis, the Troublemaker's
    /// "Blitz {1}{R}".
    Blitz {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// A way whose cost an object chosen as it is proposed reduces: emerge's or offering's
    /// sacrifice or harmonize's tap ([`ReducingKeyword`], which holds the rules of each). `parts`
    /// is the one chosen object's part, built by [`CastingOption::emerge`],
    /// [`CastingOption::harmonize`] or [`CastingOption::offering`]. `cost` is paid rather than the
    /// mana cost, but for offering, which adds nothing to the mana cost.
    Reduced {
        keyword: ReducingKeyword,
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// Bestow ([CR 702.103a](https://yawgatog.com/resources/magic-rules/#R702103a)): "'Bestow [cost]' means 'As you cast this
    /// spell, you may choose to cast it bestowed. If you do, you pay [cost] rather than its mana
    /// cost.'" A bestowed spell is cast with the face at [`crate::FaceIx::BESTOWED`]. Springheart
    /// Nantuko and Boon Satyr have it. The cost is `cost` and `parts`, as Detective's Phoenix's
    /// "Bestow--{R}, Collect evidence 6." One of mana alone is [`CastingOption::bestow`].
    Bestow {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// Disturb ([CR 702.146a](https://yawgatog.com/resources/magic-rules/#R702146a)): "'Disturb [cost]' means 'You may cast this
    /// card transformed from your graveyard by paying [cost] rather than its mana cost.'" The
    /// spell has [`crate::FaceIx::BACK`] up. Lunarch Veteran and Baithook Angler have it.
    Disturb(ManaCost),
    /// Retrace ([CR 702.81a](https://yawgatog.com/resources/magic-rules/#R70281a)): "'Retrace' means 'You may cast this card
    /// from your graveyard by discarding a land card as an additional cost to cast it.'" The
    /// additional cost is [`RETRACE_PARTS`]. Flame Jab and Raven's Crime have it.
    Retrace,
    /// Bargain ([CR 702.166a](https://yawgatog.com/resources/magic-rules/#R702166a)): "'Bargain' means 'As an additional cost to
    /// cast this spell, you may sacrifice an artifact, enchantment, or token.'" The cost is
    /// [`BARGAIN_PARTS`]. Beseech the Mirror and Candy Grapple have it.
    Bargain,
    /// Casualty N ([CR 702.153a](https://yawgatog.com/resources/magic-rules/#R702153a)): "Casualty N means 'As an additional cost
    /// to cast this spell, you may sacrifice a creature with power N or greater,' and 'When you
    /// cast this spell, if a casualty cost was paid for it, copy it." The cost is one of
    /// [`CASUALTY_PARTS`]. A Little Chat and Cut of the Profits have it.
    Casualty(u8),
    /// Casualty X, whose copy has the exception at `except` of the face's list
    /// ([`crate::Face::excepts`]), its first or its second: "Casualty X. The copy isn't legendary
    /// and has starting loyalty X." It is casualty N ([`CastingOption::Casualty`]) where the
    /// player chooses X with the creature sacrificed: X is its power as it last was on the
    /// battlefield, 0 or more ([`CASUALTY_X_PARTS`]). The trigger on the cast carries X to the copy
    /// ([`crate::CopyChange::StartingLoyaltyOfSacrificed`]). Ob Nixilis, the Adversary.
    CasualtyX { except: ExceptIx },
    /// Buyback ([CR 702.27a](https://yawgatog.com/resources/magic-rules/#R70227a)): "'Buyback [cost]' means 'You may pay an
    /// additional [cost] as you cast this spell' and 'If the buyback cost was paid, put this
    /// spell into its owner's hand instead of into that player's graveyard as it resolves.'"
    /// Capsize and Constant Mists have it.
    Buyback(ManaCost),
    /// [`CastingOption::Buyback`] whose cost has parts that are not mana, as "Buyback—Discard
    /// two cards." or "Buyback—Sacrifice three Islands."
    BuybackParts {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// Entwine ([CR 702.42a](https://yawgatog.com/resources/magic-rules/#R70242a)): "'Entwine [cost]' means 'You may choose all
    /// modes of this spell instead of just the number specified. If you do, you pay an
    /// additional [cost].'" Tooth and Nail and Barbed Lightning have it.
    Entwine {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// Multikicker ([CR 702.33c](https://yawgatog.com/resources/magic-rules/#R70233c)): "'Multikicker [cost]' means 'You may pay
    /// an additional [cost] any number of times as you cast this spell.' A multikicker cost is a
    /// kicker cost." Everflowing Chalice and Comet Storm have it.
    Multikicker(ManaCost),
    /// Aftermath ([CR 702.127a](https://yawgatog.com/resources/magic-rules/#R702127a)), listed on the half that has it:
    /// "'Aftermath' means 'You may cast this half of this split card from your graveyard,' 'This
    /// half of this split card can't be cast from any zone other than a graveyard,' and 'If this
    /// spell was cast from a graveyard, exile it instead of putting it anywhere else any time it
    /// would leave the stack.'" Cut // Ribbons and Dusk // Dawn have it.
    Aftermath,
    /// Gift ([CR 702.174a]): "The first ability is always 'As an additional cost to cast this
    /// spell, you may choose an opponent.'" It costs no mana and nothing else: choosing to pay
    /// it is the promise ([CR 702.174k]): "If a spell's controller declares the intention to
    /// pay a spell's gift cost, that spell's gift was promised." The face lists the second
    /// ability too, [`Ability::gift_enters`] on a permanent or [`crate::Effect::gift_promised`]
    /// on an instant or sorcery. Scrapshooter and Crumb and Get It have this additional cost.
    ///
    /// [CR 702.174a]: https://yawgatog.com/resources/magic-rules/#R702174a
    /// [CR 702.174k]: https://yawgatog.com/resources/magic-rules/#R702174k
    Gift,
    /// Megamorph ([CR 702.37b]), a variant of morph: "'Megamorph [cost]' means 'You may cast
    /// this card as a 2/2 face-down creature with no text, no name, no subtypes, and no mana
    /// cost by paying {3} rather than paying its mana cost' and 'As this permanent is turned
    /// face up, put a +1/+1 counter on it if its megamorph cost was paid to turn it face up.' A
    /// megamorph cost is a morph cost." The listed cost turns the permanent face up. Read with
    /// [`CastingOption::face_down_cast`]. Den Protector, Hidden Dragonslayer and Ainok
    /// Survivalist have it.
    ///
    /// [CR 702.37b]: https://yawgatog.com/resources/magic-rules/#R70237b
    Megamorph(Cost),
    /// Disguise ([CR 702.168a]): "'Disguise [cost]' means 'You may cast this card as a 2/2
    /// face-down creature with ward {2}, no name, no subtypes, and no mana cost by paying {3}
    /// rather than paying its mana cost.'" The spell's face is [`crate::FaceIx::DOWN_WARD`],
    /// and the listed cost turns the permanent face up (see CR 702.168d). Read with
    /// [`CastingOption::face_down_cast`]. Fugitive Codebreaker, Agency Outfitter and Coveted
    /// Falcon have it.
    ///
    /// [CR 702.168a]: https://yawgatog.com/resources/magic-rules/#R702168a
    Disguise(Cost),
    /// A way to cast the spell that a keyword of the [`CostKeyword`] table names: spectacle,
    /// surge, web-slinging, sneak, jump-start, mayhem, freerunning, prowl or beam me up. `cost` is its mana cost,
    /// [`ManaCost::NONE`] for jump-start, which pays the face's own mana cost; the table says
    /// the rest.
    Keyed {
        keyword: CostKeyword,
        cost: ManaCost,
    },
    /// [`CastingOption::Keyed`] whose cost is `parts` and no mana, as Escape Detection's
    /// "Freerunning—Return a blue creature you control to its owner's hand." The keyword's cost
    /// is any cost the card names ([CR 118.1]): "A cost is an action or payment necessary to
    /// take another action or to stop another action from taking place." The keyword is one
    /// that is paid rather than the mana cost and has no parts of its own.
    ///
    /// [CR 118.1]: https://yawgatog.com/resources/magic-rules/#R1181
    KeyedParts {
        keyword: CostKeyword,
        parts: &'static [CostPart],
    },
    /// Squad's cost, paid any number of times ([`CastingOption::squad`] has its rules).
    Squad(ManaCost),
    /// Conspire ([CR 702.78a]): "“Conspire” means “As an additional cost to cast this spell, you
    /// may tap two untapped creatures you control that each share a color with it” and “When
    /// you cast this spell, if its conspire cost was paid, copy it. If the spell has any
    /// targets, you may choose new targets for the copy.”" The cost is [`CONSPIRE_PARTS`] and
    /// the copy [`COPY_ON_CAST`]. Ghastly Discovery and Burn Trail have it.
    ///
    /// [CR 702.78a]: https://yawgatog.com/resources/magic-rules/#R70278a
    Conspire,
    /// "As an additional cost to cast this spell, you may collect evidence N"
    /// ([CR 701.59c]): "A spell that has an ability that allows a player to collect evidence
    /// as an additional cost to cast it may have another ability that refers to whether
    /// evidence was collected. These abilities are linked." The cost is [`Cost::collect_evidence`]'s part, and the kind
    /// [`CastingKind::Evidence`] records it, which "if evidence was collected" reads
    /// (`Condition::Paid(CastingKind::Evidence)`): Deadly Complication's and Crimestopper
    /// Sprite's "if evidence was collected".
    ///
    /// [CR 701.59c]: https://yawgatog.com/resources/magic-rules/#R70159c
    Evidence(u8),
    /// Teamwork N (see CR 702.194a): "you may tap any number of creatures you control with total
    /// power N or more", one of [`TEAMWORK_PARTS`].
    Teamwork(u8),
    /// "As an additional cost to cast this spell, you may [pay]" (see CR 601.2b), a cost no
    /// keyword names: Flood the Engine's "you may waterbend {2}". The cost is `cost` and
    /// `parts`. It is offered as a kicker is, and does not make the spell kicked.
    Additional {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// "You may cast this spell as though it had flash if you [pay `parts`] as an additional cost
    /// to cast it", or "if you pay [`cost`] more to cast it" ([CR 601.3c]): "If an effect allows a player to cast a spell as though it had
    /// flash only if an alternative or additional cost is paid, that player may begin to cast
    /// that spell as though it had flash." The cost buys the timing and nothing else, so it is
    /// paid exactly when nothing else lets the spell be cast now. While its caster could cast it
    /// as a sorcery, or something else gives it flash, it is cast without the cost and nothing is
    /// asked. No later instruction reads whether it was paid. Molten Exhale beholds a Dragon, and
    /// Harbinger of the Tides costs {2} more. The mana is part of the total cost, so what lowers
    /// the spell's cost lowers it too, and a cast without paying the mana cost still pays it.
    ///
    /// [CR 601.3c]: https://yawgatog.com/resources/magic-rules/#R6013c
    AdditionalForFlash {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// "You may cast this card from your graveyard by [`parts`] in addition to paying its other
    /// costs": the permission of an ability no keyword names, with the additional cost it
    /// asks for ([CR 118.8]): "Some spells and abilities have additional costs. An additional
    /// cost is a cost listed in a spell's rules text, or applied to a spell or ability from
    /// another effect, that its controller must pay at the same time they pay the spell's mana
    /// cost". The face's mana cost is paid too, the card may be of any type, and nothing exiles
    /// it afterwards, which are the differences from jump-start ([`CostKeyword::JumpStart`]).
    /// Alien Symbiosis has it, "by discarding a card". With no `parts` it costs nothing more:
    /// "You may cast this card from your graveyard." The permanent a spell cast this way becomes
    /// enters with a counter of the kind `enters_with`, if any: "If you do, it enters with a
    /// finality counter on it." With `only_if`, the permission is there only while that holds,
    /// read as the cast begins: "You may cast this card from your graveyard if a non-Zombie
    /// creature died this turn."
    ///
    /// [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
    FromGraveyard {
        only_if: Option<&'static crate::Condition>,
        parts: &'static [CostPart],
        enters_with: Option<CounterKind>,
    },
    /// The owner may cast this face from face-up exile for its normal cost. This permission
    /// adds no cost for the player to choose.
    FromExile,
    /// "You may cast this card from your graveyard by paying [cost] and [parts] rather than paying
    /// its mana cost.": an alternative cost ([CR 118.9]) that no keyword names, paid only to cast
    /// the card from its caster's graveyard. The card is cast at its normal timing, and nothing
    /// exiles it afterwards. "If you do" asks whether it was paid
    /// ([`CastingKind::FromGraveyard`]). Squee, Dubious Monarch and Worldheart Phoenix.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    FromGraveyardAlt {
        cost: ManaCost,
        parts: &'static [CostPart],
    },
    /// "As long as [condition], you may cast this card from your graveyard by paying [cost] rather
    /// than paying its mana cost. If you cast this card this way and it would be put into your
    /// graveyard, exile it instead.": [`CastingOption::FromGraveyardAlt`] that is there only
    /// while `only_if` holds, read as the cast begins, and that exiles its spell instead of
    /// letting it go to the graveyard. Returned to a hand it is not exiled. Glimpse the Cosmos.
    FromGraveyardAltExiled {
        only_if: &'static crate::Condition,
        cost: ManaCost,
    },
    /// "As an additional cost to cast this spell, you may sacrifice any number of [filter].
    /// This spell costs {less} less to cast for each permanent sacrificed this way." The
    /// permanents are chosen as the intention to pay is announced
    /// ([CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b)), reduce the total
    /// cost ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "plus all
    /// additional costs and cost increases, and minus all cost reductions") and are
    /// sacrificed as it is paid. Like replicate it is chosen during the cast, so it makes no
    /// separate way of casting.
    ReducingSacrifice { filter: crate::Filter, less: u8 },
    /// "As an additional cost to cast this spell, you may sacrifice one or more [filter]. When you
    /// do, copy this spell for each creature sacrificed this way": the choice of
    /// [`CastingOption::ReducingSacrifice`] with no reduction (see CR 118.8b). The face lists
    /// [`Ability::replicate`](crate::Ability::replicate) for the copies, since the number
    /// sacrificed is kept as the times a replicate cost is paid are. Plumb the Forbidden.
    OptionalSacrificeMany { filter: crate::Filter },
    /// "You may exile any number of [filter] cards from your hand": [`CastingOption::ReducingSacrifice`]
    /// with cards exiled. The spell is on the stack by then (see CR 601.2a), so it is never one of them.
    ReducingExileFromHand { filter: crate::Filter, less: u8 },
    /// The same from the graveyard, linked as [`crate::Objects::ExiledWithThis`]: Gorex, the Tombshell.
    ReducingExileFromGraveyard { filter: crate::Filter, less: u8 },
    /// "As an additional cost to cast this spell, you may tap any number of untapped [filter]
    /// you control. This spell costs {less} less to cast for each creature tapped this way."
    /// [`CastingOption::ReducingSacrifice`] with creatures tapped for permanents sacrificed. One
    /// that came under its controller's control this turn may be tapped, since the cost has no
    /// tap symbol of that creature's
    /// ([CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026)).
    ReducingTap { filter: crate::Filter, less: u8 },
    /// Disguise whose cost is reduced by {1} for each of a number of things: "Disguise {5}{R}.
    /// This cost is reduced by {1} for each instant and sorcery card in your graveyard."
    /// (Fugitive Codebreaker). It is [`CastingOption::Disguise`] in every other way. `less` is
    /// counted for the permanent's controller as they begin to turn it face up, and comes off
    /// the generic mana of `cost` only ([CR 118.7a]): "They can't affect the colored or
    /// colorless mana components of that cost." Casting the card face down still costs {3}.
    ///
    /// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
    DisguiseReduced {
        cost: Cost,
        less: &'static crate::Amount,
    },
}

mod any_number;
mod kind;
mod parts;

pub use any_number::AnyNumber;
pub use kind::OptionKind;

pub(super) use parts::DISCARD_INSTEAD_PARTS;
pub use parts::{
    BARGAIN_PARTS, CASUALTY_PARTS, CASUALTY_X_COPIES, CASUALTY_X_PARTS, CONSPIRE_PARTS,
    COPY_ON_CAST, ESCAPE_EXILES, RETRACE_PARTS, TEAMWORK_PARTS,
};

/// When the ability a paid option supplies ([`CastingOption::trigger`]) triggers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionTrigger {
    /// As the spell becomes cast
    /// ([CR 601.2i](https://yawgatog.com/resources/magic-rules/#R6012i)): "Any abilities that
    /// trigger when a spell is cast or put onto the stack trigger at this time."
    Cast,
    /// As the spell becomes a permanent: a delayed ability that receives the new permanent
    /// as [`crate::Objects::TriggeredOn`] (see
    /// [CR 608.3g](https://yawgatog.com/resources/magic-rules/#R6083g)). Dash, warp and blitz.
    Resolution,
    /// As the card is exiled instead of being discarded, madness's second ability.
    Exiled,
}

impl CastingOption {
    /// The subtype of permanent whose mana alone pays for a spell cast with this option
    /// ([`CastingOption::AlternativeFrom`]), if it limits its mana.
    pub const fn mana_from(self) -> Option<crate::Subtype> {
        if let CastingOption::AlternativeFrom { from, .. } = self {
            Some(from)
        } else {
            None
        }
    }

    /// The ability the paid option supplies, and when it triggers. Madness supplies its cast
    /// as the card is exiled instead of being discarded ([`crate::MADNESS_CAST`]), and blitz
    /// its sacrifice at the next end step ([`Ability::BLITZ_SACRIFICE`]).
    pub const fn trigger(self) -> Option<(OptionTrigger, &'static Ability)> {
        match self {
            CastingOption::Dash(_) => Some((OptionTrigger::Resolution, &Ability::DASH_RETURN)),
            CastingOption::Warp { .. } => {
                Some((OptionTrigger::Resolution, const { &Ability::warp() }))
            }
            CastingOption::Casualty(_) | CastingOption::Conspire => {
                Some((OptionTrigger::Cast, &COPY_ON_CAST))
            }
            CastingOption::CasualtyX { except } => {
                Some((OptionTrigger::Cast, &CASUALTY_X_COPIES[except.index()]))
            }
            CastingOption::Madness(_) => Some((OptionTrigger::Exiled, &crate::MADNESS_CAST)),
            CastingOption::Blitz { .. } => {
                Some((OptionTrigger::Resolution, &Ability::BLITZ_SACRIFICE))
            }
            CastingOption::Kicker { .. }
            | CastingOption::Offspring(_)
            | CastingOption::Replicate { .. }
            | CastingOption::ReducingSacrifice { .. }
            | CastingOption::OptionalSacrificeMany { .. }
            | CastingOption::ReducingExileFromHand { .. }
            | CastingOption::ReducingExileFromGraveyard { .. }
            | CastingOption::ReducingTap { .. }
            | CastingOption::Impending { .. }
            | CastingOption::Awaken { .. }
            | CastingOption::Rewritten { .. }
            | CastingOption::Evoke { .. }
            | CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            | CastingOption::AlternativeFrom { .. }
            | CastingOption::Escape { .. }
            | CastingOption::Mutate { .. }
            | CastingOption::Morph(_)
            | CastingOption::Megamorph(_)
            | CastingOption::Disguise(_)
            | CastingOption::DisguiseReduced { .. }
            | CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::Miracle(_)
            | CastingOption::Flashback { .. }
            | CastingOption::FlashbackMinX { .. }
            | CastingOption::Foretell(_)
            | CastingOption::Reduced { .. }
            | CastingOption::Bestow { .. }
            | CastingOption::Disturb(_)
            | CastingOption::FromExile
            | CastingOption::Retrace
            | CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. }
            | CastingOption::Bargain
            | CastingOption::Gift
            | CastingOption::Buyback(_)
            | CastingOption::BuybackParts { .. }
            | CastingOption::Entwine { .. }
            | CastingOption::Multikicker(_)
            | CastingOption::Keyed { .. }
            | CastingOption::KeyedParts { .. }
            | CastingOption::Squad(_)
            | CastingOption::Evidence(_)
            | CastingOption::Teamwork(_)
            | CastingOption::Additional { .. }
            | CastingOption::AdditionalForFlash { .. }
            | CastingOption::Aftermath => None,
        }
    }

    /// A way to cast the spell for the cost a keyword of the [`CostKeyword`] table names
    /// ([`CastingOption::Keyed`]), as a card file writes it: "Surge {3}{U}{U}" is
    /// `CastingOption::keyed(CostKeyword::Surge, mana("{3}{U}{U}"))`.
    pub const fn keyed(keyword: CostKeyword, cost: ManaCost) -> CastingOption {
        CastingOption::Keyed { keyword, cost }
    }

    /// "Mutate [cost]", whose mutating creature spell's ability is the face's ability at
    /// `ability`, counting from 0: [`CastingOption::Mutate`], as a card file writes it.
    pub const fn mutate(cost: ManaCost, ability: u8) -> CastingOption {
        CastingOption::Mutate {
            cost,
            ability: AbilityIx::new(ability),
        }
    }

    /// The face's ability that only a spell cast with this option paid has: an overloaded or
    /// cleaved spell's changed text, or a mutating creature spell's target and merge.
    pub const fn ability(self) -> Option<AbilityIx> {
        match self {
            CastingOption::Rewritten { ability, .. } | CastingOption::Mutate { ability, .. } => {
                Some(ability)
            }
            CastingOption::Kicker { .. }
            | CastingOption::Offspring(_)
            | CastingOption::Replicate { .. }
            | CastingOption::ReducingSacrifice { .. }
            | CastingOption::OptionalSacrificeMany { .. }
            | CastingOption::ReducingExileFromHand { .. }
            | CastingOption::ReducingExileFromGraveyard { .. }
            | CastingOption::ReducingTap { .. }
            | CastingOption::Impending { .. }
            | CastingOption::Awaken { .. }
            | CastingOption::Evoke { .. }
            | CastingOption::Dash(_)
            | CastingOption::Warp { .. }
            | CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            | CastingOption::AlternativeFrom { .. }
            | CastingOption::Escape { .. }
            | CastingOption::Morph(_)
            | CastingOption::Megamorph(_)
            | CastingOption::Disguise(_)
            | CastingOption::DisguiseReduced { .. }
            | CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::Miracle(_)
            | CastingOption::Flashback { .. }
            | CastingOption::FlashbackMinX { .. }
            | CastingOption::Madness(_)
            | CastingOption::Foretell(_)
            | CastingOption::Blitz { .. }
            | CastingOption::Reduced { .. }
            | CastingOption::Bestow { .. }
            | CastingOption::Disturb(_)
            | CastingOption::FromExile
            | CastingOption::Retrace
            | CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. }
            | CastingOption::Bargain
            | CastingOption::Gift
            | CastingOption::Casualty(_)
            | CastingOption::CasualtyX { .. }
            | CastingOption::Conspire
            | CastingOption::Buyback(_)
            | CastingOption::BuybackParts { .. }
            | CastingOption::Entwine { .. }
            | CastingOption::Multikicker(_)
            | CastingOption::Keyed { .. }
            | CastingOption::KeyedParts { .. }
            | CastingOption::Squad(_)
            | CastingOption::Evidence(_)
            | CastingOption::Teamwork(_)
            | CastingOption::Additional { .. }
            | CastingOption::AdditionalForFlash { .. }
            | CastingOption::Aftermath => None,
        }
    }

    /// The kind of cost paid by choosing this option, which an effect may ask about later.
    /// Morph, fuse, prototype, bestow and disturb select a different set of spell
    /// characteristics, which supply the base cost and say what was cast. Nothing asks later
    /// whether emerge, retrace, casualty, conspire, buyback, entwine, aftermath or a cost paid for
    /// flash was paid. A
    /// multikicker cost is a kicker cost ([CR 702.33c]), so "if it was kicked" reads it
    /// ([CR 702.33d]): "If a spell's controller declares the intention to pay any of that
    /// spell's kicker costs, that spell has been 'kicked.'" Squad's cost is no kicker cost, so
    /// a squad spell is not kicked.
    ///
    /// [CR 702.33c]: https://yawgatog.com/resources/magic-rules/#R70233c
    /// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
    pub const fn kind(self) -> Option<CastingKind> {
        Some(match self {
            CastingOption::Kicker { .. } | CastingOption::Multikicker(_) => CastingKind::Kicker,
            CastingOption::Offspring(_) => CastingKind::Offspring,
            CastingOption::Replicate { .. } => CastingKind::Replicate,
            CastingOption::Impending { .. } => CastingKind::Impending,
            CastingOption::Awaken { .. } => CastingKind::Awaken,
            CastingOption::Rewritten { keyword, .. } => return keyword.kind(),
            CastingOption::Evoke { .. } => CastingKind::Evoke,
            CastingOption::Dash(_) => CastingKind::Dash,
            CastingOption::Warp { .. } => CastingKind::Warp,
            CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            | CastingOption::AlternativeFrom { .. } => CastingKind::Alternative,
            CastingOption::Escape { .. } => CastingKind::Escape,
            CastingOption::Mutate { .. } => CastingKind::Mutate,
            CastingOption::Miracle(_) => CastingKind::Miracle,
            CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. } => {
                CastingKind::Flashback
            }
            CastingOption::Madness(_) => CastingKind::Madness,
            CastingOption::Blitz { .. } => CastingKind::Blitz,
            CastingOption::Foretell(_) => CastingKind::Foretell,
            CastingOption::Bargain => CastingKind::Bargain,
            CastingOption::Gift => CastingKind::Gift,
            CastingOption::Evidence(_) => CastingKind::Evidence,
            CastingOption::Teamwork(_) => CastingKind::Teamwork,
            CastingOption::Additional { .. } => CastingKind::Additional,
            CastingOption::Keyed { keyword, .. } | CastingOption::KeyedParts { keyword, .. } => {
                return keyword.kind();
            }
            CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. } => CastingKind::FromGraveyard,
            CastingOption::Morph(_)
            | CastingOption::Megamorph(_)
            | CastingOption::Disguise(_)
            | CastingOption::DisguiseReduced { .. }
            | CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::Reduced { .. }
            | CastingOption::Bestow { .. }
            | CastingOption::Disturb(_)
            | CastingOption::FromExile
            | CastingOption::Retrace
            | CastingOption::FromGraveyard { .. }
            | CastingOption::Casualty(_)
            | CastingOption::CasualtyX { .. }
            | CastingOption::Conspire
            | CastingOption::Buyback(_)
            | CastingOption::BuybackParts { .. }
            | CastingOption::Entwine { .. }
            | CastingOption::Squad(_)
            | CastingOption::ReducingSacrifice { .. }
            | CastingOption::OptionalSacrificeMany { .. }
            | CastingOption::ReducingExileFromHand { .. }
            | CastingOption::ReducingExileFromGraveyard { .. }
            | CastingOption::ReducingTap { .. }
            | CastingOption::AdditionalForFlash { .. }
            | CastingOption::Aftermath => {
                return None;
            }
        })
    }

    /// The cost that turns a permanent cast face down with this option face up, and the face
    /// the spell has: [`crate::FaceIx::DOWN`] for morph and megamorph, and
    /// [`crate::FaceIx::DOWN_WARD`] for disguise, which adds ward {2}. Every reader of a
    /// face-down cast asks this, so the three keywords are one path. The cost is the one printed,
    /// before what [`CastingOption::DisguiseReduced`] takes off it.
    pub const fn face_down_cast(&self) -> Option<(Cost, crate::FaceIx)> {
        match *self {
            CastingOption::Morph(cost) | CastingOption::Megamorph(cost) => {
                Some((cost, crate::FaceIx::DOWN))
            }
            CastingOption::Disguise(cost) | CastingOption::DisguiseReduced { cost, .. } => {
                Some((cost, crate::FaceIx::DOWN_WARD))
            }
            CastingOption::Gift
            | CastingOption::ReducingSacrifice { .. }
            | CastingOption::OptionalSacrificeMany { .. }
            | CastingOption::ReducingExileFromHand { .. }
            | CastingOption::ReducingExileFromGraveyard { .. }
            | CastingOption::ReducingTap { .. }
            | CastingOption::Kicker { .. }
            | CastingOption::Offspring(_)
            | CastingOption::Impending { .. }
            | CastingOption::Awaken { .. }
            | CastingOption::Rewritten { .. }
            | CastingOption::Evoke { .. }
            | CastingOption::Alternative { .. }
            | CastingOption::AlternativeAsInstant { .. }
            | CastingOption::AlternativeFrom { .. }
            | CastingOption::Escape { .. }
            | CastingOption::Mutate { .. }
            | CastingOption::Fuse
            | CastingOption::Prototype { .. }
            | CastingOption::Dash(_)
            | CastingOption::Warp { .. }
            | CastingOption::Miracle(_)
            | CastingOption::Flashback { .. }
            | CastingOption::FlashbackMinX { .. }
            | CastingOption::Replicate { .. }
            | CastingOption::Madness(_)
            | CastingOption::Foretell(_)
            | CastingOption::Blitz { .. }
            | CastingOption::Reduced { .. }
            | CastingOption::Bestow { .. }
            | CastingOption::Disturb(_)
            | CastingOption::FromExile
            | CastingOption::Retrace
            | CastingOption::FromGraveyard { .. }
            | CastingOption::FromGraveyardAlt { .. }
            | CastingOption::FromGraveyardAltExiled { .. }
            | CastingOption::Bargain
            | CastingOption::Casualty(_)
            | CastingOption::CasualtyX { .. }
            | CastingOption::Conspire
            | CastingOption::Buyback(_)
            | CastingOption::BuybackParts { .. }
            | CastingOption::Entwine { .. }
            | CastingOption::Multikicker(_)
            | CastingOption::Keyed { .. }
            | CastingOption::KeyedParts { .. }
            | CastingOption::Squad(_)
            | CastingOption::Evidence(_)
            | CastingOption::Teamwork(_)
            | CastingOption::Additional { .. }
            | CastingOption::AdditionalForFlash { .. }
            | CastingOption::Aftermath => None,
        }
    }

    /// Whether it is paid rather than the mana cost
    /// ([CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)) instead of on top of
    /// it.
    #[inline]
    pub fn is_alternative(self) -> bool {
        matches!(
            self,
            CastingOption::Impending { .. }
                | CastingOption::Awaken { .. }
                | CastingOption::Rewritten { .. }
                | CastingOption::Evoke { .. }
                | CastingOption::Dash(_)
                | CastingOption::Warp { .. }
                | CastingOption::Alternative { .. }
                | CastingOption::AlternativeAsInstant { .. }
                | CastingOption::AlternativeFrom { .. }
                | CastingOption::Escape { .. }
                | CastingOption::Mutate { .. }
                | CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_)
                | CastingOption::DisguiseReduced { .. }
                | CastingOption::Miracle(_)
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Madness(_)
                | CastingOption::Foretell(_)
                | CastingOption::Blitz { .. }
                | CastingOption::Bestow { .. }
                | CastingOption::Disturb(_)
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::FromGraveyardAltExiled { .. }
        ) || matches!(self, CastingOption::Reduced { keyword, .. } if keyword.alternative())
            || self.cost_keyword().is_some_and(CostKeyword::alternative)
    }

    /// Whether it is a way printed on a face to cast the card from a graveyard: escape (see
    /// CR 702.138a), flashback (see CR 702.34a), disturb (see CR 702.146a), retrace (see
    /// CR 702.81a), aftermath (see CR 702.127a) or a keyed way whose zone is the graveyard,
    /// jump-start (see CR 702.133a) or mayhem (see CR 702.187b), beam me up (see CR 702.196a), harmonize (see CR 702.180a),
    /// or a way no keyword names ([`CastingOption::FromGraveyard`],
    /// [`CastingOption::FromGraveyardAlt`], [`CastingOption::FromGraveyardAltExiled`]). Only a
    /// card in its caster's graveyard may be cast for one, and only for one.
    pub const fn from_graveyard(self) -> bool {
        matches!(
            self,
            CastingOption::Escape { .. }
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Disturb(_)
                | CastingOption::Retrace
                | CastingOption::FromGraveyard { .. }
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::FromGraveyardAltExiled { .. }
                | CastingOption::Aftermath
        ) || matches!(self, CastingOption::Keyed { keyword, .. }
            | CastingOption::KeyedParts { keyword, .. }
            if matches!(keyword.zone(), Zone::Graveyard))
            || matches!(self, CastingOption::Reduced { keyword, .. }
            if matches!(keyword.zone(), Zone::Graveyard))
    }

    /// "Prototype [cost] -- [power]/[toughness]" ([`CastingOption::Prototype`]), as the card
    /// store's generated face writes it.
    pub const fn prototype(cost: ManaCost, power: i8, toughness: i8) -> CastingOption {
        CastingOption::Prototype {
            cost,
            power,
            toughness,
        }
    }
}
