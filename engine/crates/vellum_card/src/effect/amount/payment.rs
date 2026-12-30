//! [`PaidAmount`], the numbers that paying for something settles.

use crate::effect::Objects;

/// A number settled by what was paid or spent to cast a spell, to activate an ability or to meet
/// another cost ([CR 601.2h]): "The player pays the total cost." [`super::Amount::Paid`] holds one.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaidAmount {
    /// "The amount of {E} paid this way": how many counters the last
    /// [`crate::Effect::MayPayAnyCounters`] of the resolution had paid, however many
    /// instructions have followed it, and 0 where nothing was paid or nobody was asked
    /// ([CR 107.14]): "To pay {E}, a player removes one energy counter from themselves." Wheel
    /// of Potential draws that many and Suppression Ray chooses up to that many.
    ///
    /// In an activated ability whose cost removes any number or all of the counters of a kind
    /// ([`crate::cost::Removed`]), or X of them from among permanents
    /// ([`crate::cost::CostPart::remove_counters_among_x`]), how many it removed: "for each storage counter removed this
    /// way", "that much". Fountain of Cho and Essence Bottle.
    ///
    /// [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
    CountersPaid,
    /// "The total power of the sacrificed creatures": of all the permanents that the additional
    /// cost of a spell sacrificed, as many as its caster liked
    /// ([`crate::cost::CostPart::sacrifice_any_number`]), the powers they had as they last were on
    /// the battlefield, added together ([CR 608.2h]): "the effect uses the object's last known
    /// information." It is 0 where none was sacrificed. The spell keeps the total as its X, so a
    /// copy of it has it too, and no other cost of the spell has an {X}. Corpse Cobble.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    TotalPowerPaid,
    /// "The life paid as [this] entered" ([`crate::Rewrite::PayLifeAsEnters`]), and 0 for a permanent
    /// that paid none. Only of [`Objects::This`], in an ability that has no X of its own and
    /// counts nothing that paid for it: an ability
    /// on the stack still reads it once its source has left ([CR 608.2h]). A permanent that becomes a
    /// copy of this one later paid nothing. Phyrexian Processor.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    EntryLifePaid(Objects),
    /// "That much life", of "if life was paid to activate it": life actually paid in this
    /// activation's cost, the activated ability that the ability triggered on, read from its entry
    /// on the stack or as it left ([CR 608.2h]). A cost that says a number of life counts that
    /// number, and a cost of X life the X. Life paid for a Phyrexian mana symbol counts too. 0 for an ability
    /// whose cost paid no life, and of any objects but [`Objects::TriggeredOn`]. Verrak, Warped
    /// Sengir.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    LifePaidToActivate(Objects),
    /// "The number of colors of mana spent to cast this spell", what converge spells read (an
    /// ability word, [CR 207.2c]): each of white, blue, black, red and green counted once
    /// however much of it was spent, and colorless mana not at all, as sunburst counts
    /// ([CR 702.44a]): "for each color of mana spent to cast it." A copy of the spell was not
    /// cast and reads 0 ([CR 707.10]): "a copy of a spell isn't cast". Prismatic Ending, Radiant
    /// Flames and Painful Truths read it. Kept only in a game with a card that reads it
    /// (`vellum_kernel`'s `Capability::ColorsSpent`).
    ///
    /// [CR 207.2c]: https://yawgatog.com/resources/magic-rules/#R2072c
    /// [CR 702.44a]: https://yawgatog.com/resources/magic-rules/#R70244a
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    ColorsSpent,
    /// "The number of colors of mana spent to activate this ability", as "if exactly three colors
    /// of mana were spent to activate this ability" asks: [`PaidAmount::ColorsSpent`] of the activated
    /// ability that reads it. Colorless is no color. A copy of the ability was put on the stack
    /// and not activated, so it reads 0. Only an ability with no X reads it, because the ability's
    /// stack entry keeps the colors where it would keep X. Paragon of Modernity.
    ActivationColorsSpent,
    /// "Each mana from [a subtype] spent to activate this ability": how much of it permanents of
    /// that subtype made, a Treasure sacrificed for its mana among them
    /// ([`crate::Condition::ActivationSpentFrom`] asks whether any did). Unlike
    /// [`PaidAmount::ManaSpentFrom`], it is never what cast the permanent. A copy of the ability was
    /// not activated, so it reads 0. Only an ability with no X that reads nothing else of its
    /// activation's mana may have it, because the ability's stack entry keeps the number where it
    /// would keep X. Mr. House, President and CEO.
    ActivationManaFrom(crate::Subtype),
    /// "The number of colors of mana spent to cast [that spell]": [`PaidAmount::ColorsSpent`] of the
    /// spell `Objects` names, so 0 is "no colored mana was spent to cast it". A copy was not cast
    /// and reads 0 (see CR 707.10); a triggering spell that has left the stack uses its last known
    /// information (see CR 608.2h). A game with a card that reads it keeps the colors spent on
    /// every spell. Void Mirror, Magmablood Archaic.
    ColorsSpentOf(Objects),
    /// "The amount of mana spent to cast [objects]": the total amount of mana spent to cast
    /// the spell, or the spell that became that permanent, regardless of color. A copy of a
    /// spell was not cast and reads 0 ([CR 707.10]): "a copy of a spell isn't cast". A spell
    /// cast without spending mana (such as for an alternative cost of {0} or under Omniscience)
    /// reads 0. Mockingbird reads it of `Objects::This` as it enters; Lavinia, Azorius Renegade
    /// and Nix read it of the spell being cast or targeted. Kept only in a game with a card
    /// that reads it (`vellum_kernel`'s `Capability::ManaSpent` / `Capability::ManaSpentOnAnySpell`).
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    ManaSpent(Objects),
    /// "[For] each mana from a [subtype] spent to cast [objects]": how much of the mana spent
    /// to cast the spell, or the spell that became that permanent, was made by an ability of a
    /// permanent with the subtype `from` ([CR 106.3]): "If mana is produced by an ability, the
    /// source of that mana is the source of that ability". The source is judged as it makes the
    /// mana, so mana still counts once its source has left the battlefield or lost the subtype. A
    /// copy of a spell and a permanent that was not cast read 0 ([CR 707.10]): "a copy of a spell isn't cast".
    ///
    /// Only an ability of the object itself may read it, on the stack or as the permanent
    /// enters, or an ability that triggers as you cast a spell, of that spell
    /// ([`Objects::TriggeredOn`]), or, of [`Objects::Those`], the amount of a
    /// [`crate::Replacement::others_enter_with_counters`], about the permanent entering. Mana from such a source is marked, and a payment for a spell that reads it takes
    /// that mana first, only in a game with a card that reads it (`vellum_kernel`'s
    /// `Capability::MarksMana`). Bat Colony reads it of a Cave.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    ManaSpentFrom {
        objects: Objects,
        from: crate::Subtype,
    },
    /// "Three or more mana from creatures was spent to cast it": [`PaidAmount::ManaSpentFrom`] of
    /// permanents with one of the card types `from` ([CR 106.3]): "If mana is produced by an
    /// ability, the source of that mana is the source of that ability". A permanent is judged as
    /// it makes the mana, so an animated land's mana is mana from a creature.
    ///
    /// `objects` is the object itself or the permanent entering, as there, or the spell that a
    /// "whenever you cast [a card type] spell" ability triggered on. Such an ability carries the
    /// number, so that it is known once the spell has left the stack (see CR 608.2h). Inga and
    /// Esika, Coin of Mastery.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    ManaSpentFromType {
        objects: Objects,
        from: crate::Types,
    },
    /// "The amount of {S} spent to cast this spell" ([CR 107.4h]): "The {S} symbol can also be used
    /// to refer to mana of any type produced by a snow source spent to pay a cost." It is
    /// [`PaidAmount::ManaSpentFrom`] of snow permanents, read of the object itself alone, on the stack or
    /// as the permanent enters. Graven Lore.
    ///
    /// [CR 107.4h]: https://yawgatog.com/resources/magic-rules/#R1074h
    SnowManaSpent,
    /// The mana spent to cast the permanents a "one or more permanents enter" trigger is about,
    /// all of them together, as Satoru, the Infiltrator's "if none of them were cast or no mana
    /// was spent to cast them" asks: that is 0 when no mana was spent on any of them. One put onto
    /// the battlefield without being cast adds nothing, and neither does a token. It is counted as
    /// the ability triggers and kept with it, so the answer is the same as it resolves (see
    /// [CR 603.4]), whatever has left since: "it checks the stated condition again as it resolves."
    ///
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
    ManaSpentOnEntrants,
    /// "[For] each {U} spent to cast it": how much mana of one color was spent to cast the
    /// spell, or the spell that became the permanent, read of [`Objects::This`] alone
    /// ([CR 106.3], [CR 707.10]): a copy of a spell and a permanent that was not cast read 0.
    /// "For each {U}{U}" is half of it, rounded down ([`super::Amount::DividedBy`]). An enters
    /// trigger keeps the number as it triggers, since what was spent never changes
    /// ([CR 608.2h]).
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    ColorSpent(Objects, crate::ManaColor),
    /// “The amount of that color of mana spent on X”, by the resolving spell, whose {X} only mana of
    /// two colors may pay for ([`crate::CostPart::SpendOnlyOnXColors`]). Mana spent on the rest of the
    /// cost doesn't count, and of mana that could have paid for either part, as much as can counts
    /// for X. A copy of the spell reads 0 ([CR 707.10]). Soul Burn.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    ColorSpentOnX(crate::ManaColor),
    /// "For each {B} or {R} spent this way": how much mana of any of these colors was spent to
    /// pay the permanent's cumulative upkeep, carried on a [`crate::TriggerEvent::CumulativeUpkeepPaid`]
    /// trigger. Balduvian Fallen.
    UpkeepManaSpent(crate::Colors),
    /// "For each time its replicate cost was paid", replicate's copy count ([CR 702.56a]):
    /// "When you cast this spell, if a replicate cost was paid for it, copy it for each time
    /// its replicate cost was paid." Recorded on the cast trigger as the spell becomes cast;
    /// in any other ability it is 0.
    ///
    /// [CR 702.56a]: https://yawgatog.com/resources/magic-rules/#R70256a
    TimesReplicated,
    /// "For each time it was kicked", a multikicker spell's or its permanent's count
    /// ([CR 702.33d]): "If a spell has two kicker costs or has multikicker, it may be kicked
    /// multiple times." Everflowing Chalice.
    ///
    /// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
    TimesKicked,
    /// "For each additional [cost] you paid": how many times the caster of the spell paid its nth
    /// cost that may be paid any number of times ([`crate::CastingOption::Repeated`]), counted
    /// from 0. A copy of the spell has the same number (see CR 707.10). Taste of Paradise.
    TimesPaid(u8),
    /// "The number of times that spell was kicked", of the spell a cast trigger is about.
    TimesKickedOf(Objects),
    /// "For each creature sacrificed this way", of a permanent that enters with counters: how many
    /// permanents its spell's own ability sacrificed ([`crate::KeywordEffect::RememberSacrificedOnSpell`]).
    /// It is 0 for a permanent that was not cast, a copy of the spell among them.
    SacrificedForSpell,
    /// "The sacrificed creature's toughness": the last known toughness of the creature sacrificed
    /// for its permanent's emerge cost (see CR 702.119a and CR 608.2h), 0 if none was.
    EmergeToughness,
    /// "[For] each creature that crewed it this turn": how many creatures were tapped this turn
    /// to pay the cost of this Vehicle's crew ability ([CR 702.122b]): "A creature 'crews a
    /// Vehicle' when it's tapped to pay the cost to activate a Vehicle's crew ability." A
    /// creature that has left the battlefield since still counts ([CR 608.2i]): "they don't need
    /// to be currently in the zone they were in at the time of that previous game state or
    /// action". Whether the crew ability resolved doesn't matter. Luxurious Locomotive.
    ///
    /// [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i
    /// [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
    CrewersThisTurn,
    /// "If it was crewed by exactly two creatures": how many creatures were tapped to pay the cost of
    /// the crew ability whose resolution made this Vehicle become crewed ([CR 702.122c]): "A Vehicle
    /// is 'crewed by' a creature if that creature was tapped to pay the cost to activate that
    /// Vehicle's crew ability." Read by a trigger on becoming crewed, which records the number. The
    /// creatures of the turn's other crew abilities don't count, as they do for
    /// [`PaidAmount::CrewersThisTurn`]. Mighty Servant of Leuk-o.
    ///
    /// [CR 702.122c]: https://yawgatog.com/resources/magic-rules/#R702122c
    CrewPaymentCount,
}
