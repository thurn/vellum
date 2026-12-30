//! [`Amount`], the vocabulary of numbers an instruction can name.

use crate::counter::CounterKind;
use crate::effect::{Objects, Players, Span, Tally};
use crate::index::SpecIx;
use crate::{Colors, Keywords, Stat};

use super::{DividedTotal, Quality};

/// A number an instruction uses, read as the instruction is reached ([CR 608.2h]): "If an effect
/// requires information from the game (such as the number of creatures on the battlefield), the
/// answer is determined only once, when the effect is applied." It is never less than zero
/// ([CR 107.1b]): "If a calculation that would determine the result of an effect yields a negative
/// number, zero is used instead".
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Amount {
    /// A number printed on the card: "two cards", "3 life".
    Fixed(u8),
    /// X ([CR 107.3]): "Many objects use the letter X as a placeholder for a number that needs to
    /// be determined." The value announced for the spell or ability ([CR 107.3a]). After an
    /// [`crate::Effect::MayPay`] of a cost with {X} in it, the value the player chose as they paid
    /// ([CR 107.3f]), however many instructions have followed the payment: "If you do, you gain X
    /// life and draw X cards" draws X cards whatever the life gained became.
    ///
    /// [CR 107.3]: https://yawgatog.com/resources/magic-rules/#R1073
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    /// [CR 107.3f]: https://yawgatog.com/resources/magic-rules/#R1073f
    X,
    /// "2ˣ": two raised to the power of [`Amount::X`], which is one where X is 0
    /// ([CR 107.3a]). Walking it visits [`Amount::X`] too, because it reads the same X.
    /// Mathemagics.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    TwoToTheX,
    /// "For each creature chosen before it", in what a
    /// [`crate::ChoiceEffect::ModifyInChosenOrder`] does for each creature: how many were chosen
    /// before that one, so 0 for the first. It is 0 anywhere else.
    ChosenBefore,
    /// "That many", "that much": how many or how much the instruction before did (the
    /// [module](crate::effect) says which instruction that is): the cards it drew or
    /// discarded, the life gained or lost, the counters put or removed, the objects it moved.
    ThatMany,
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
    /// "For each card you put on top of your library" after a surveil: how many cards the last
    /// [`crate::Effect::Surveil`] of the resolution left on top, however many instructions have
    /// followed it, and 0 with no surveil before ([CR 701.25a]): "To “surveil N” means to look at
    /// the top N cards of your library, then put any number of them into your graveyard and the
    /// rest on top". With fewer cards than N in the library it is less than N less those put into
    /// the graveyard. Starving Revenant.
    ///
    /// [CR 701.25a]: https://yawgatog.com/resources/magic-rules/#R70125a
    KeptOnTop,
    /// "For each planeswalker destroyed this way": how many permanents this resolution's
    /// instructions to destroy have destroyed, however many have followed. A token counts, and one
    /// that indestructible or regeneration kept does not (see CR 701.8a). The Elderspell.
    DestroyedThisWay,
    /// "The total mana value of permanents destroyed this way": the mana values that the
    /// permanents this resolution destroyed had as they last were on the battlefield, added
    /// together ([CR 608.2h]): "the effect uses the object's last known information." One that
    /// indestructible or regeneration kept adds nothing (see CR 701.8a). Convert to Slime.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    ManaValueDestroyed,
    /// "For each nontoken creature you controlled that was destroyed this way":
    /// [`Amount::DestroyedThisWay`] of the permanents that the filter matched as they last were
    /// on the battlefield, its [`crate::Filter::Whose`] asking who controlled each then
    /// ([CR 608.2h]): "the effect uses the object's last known information." Ceaseless Conflict.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    DestroyedMatching(&'static crate::Filter),
    /// "For each land sacrificed this way, its controller": [`Amount::DestroyedMatching`] of what
    /// the last instruction to sacrifice anything sacrificed. Wave of Vitriol.
    SacrificedMatching(&'static crate::Filter),
    /// "The total power of creatures they controlled that were exiled this way": the powers,
    /// added together, that the permanents this resolution's instructions exiled had as they last
    /// were on the battlefield, of those the filter matched then, as for
    /// [`Amount::DestroyedMatching`]. Oversimplify.
    PowerExiledMatching(&'static crate::Filter),
    /// "That much", or "that spell's mana value" of a spell long gone, in a delayed triggered
    /// ability: the number it carries from the effect that made it ([`crate::Effect::Delay`]),
    /// settled as that effect was applied (CR 608.2h). A damage trigger can also carry the
    /// amount of damage that triggered it. [CR 603.7c]: "A delayed triggered ability
    /// that refers to a particular object still affects it even if the object changes
    /// characteristics."
    ///
    /// A trigger that [counts entrants](crate::Ability::counts_entrants) carries the number
    /// of matching permanents as they entered ("that many"), and one that
    /// [counts exiled cards](crate::Ability::counts_exiled) the number of cards exiled.
    ///
    /// [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c
    Carried,
    /// "For each [of them] [player] controlled": how many of the permanents the instruction before
    /// took from the battlefield these players controlled as it did, as "for each creature exiled
    /// this way, its controller searches" counts for each controller ([CR 608.2h]): "the effect
    /// uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    ThoseOf(Players),
    /// How many hand cards and permanents those players owned in this shuffle.
    ShuffledFor(Players),
    /// "That many", of what these players discarded in this resolution, wherever it went
    /// ([CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a)). Dark Deal.
    DiscardedThisWayBy(Players),
    /// "For each 1 life they paid this way" ([`super::PlayersEffect::PayLifeInTurns`]).
    LifePaidThisWayBy(Players),
    /// "The number of [objects]", "for each [object]".
    Count(&'static Objects),
    /// "[n] for each ...": `n` times an amount, as "2 life for each card in your hand".
    Times(u8, &'static Amount),
    /// "[amount] plus [n]", as "its toughness is equal to that number plus 1".
    Plus(u8, &'static Amount),
    /// The first less the second, never below 0 (a definition of power or toughness keeps the
    /// sign of a number less the highest life total): "if you have fewer than eight cards in hand,
    /// draw cards equal to the difference" (Doctor Octopus, Master Planner). See
    /// [CR 107.1b](https://yawgatog.com/resources/magic-rules/#R1071b): "If a calculation that
    /// would determine the result of an effect yields a negative number, zero is used instead".
    Difference(&'static Amount, &'static Amount),
    /// "The difference between [amount] and [amount]": how far apart the two are, whichever is
    /// greater, as Doran, Besieged by Time's ruling says: "subtract the smaller of those two
    /// numbers from the larger one." A number below zero counts as it is ([CR 107.1b]: "If a
    /// calculation or comparison needs to use a negative value, it does so."), so a -1/3 creature's
    /// power and toughness differ by 4.
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    AbsoluteDifference(&'static Amount, &'static Amount),
    /// "[amount] plus [amount]", or "for each [object] and each [object]": the two numbers
    /// added, each found on its own as the instruction is reached ([CR 608.2h]), so an object
    /// both count is counted twice. An Equipment creature adds 2 to Slash of Light's "the number
    /// of creatures you control plus the number of Equipment you control". Cid, Timeless
    /// Artificer's "+1/+1 for each Artificer you control and each Artificer card in your
    /// graveyard" is the other wording.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    Sum(&'static Amount, &'static Amount),
    /// "Half [amount], rounded up" (or "rounded down" when `round_up` is false).
    Half { of: &'static Amount, round_up: bool },
    /// Divide `of` by `divisor`, rounding up when `round_up` is true and down otherwise (0 if
    /// `of` <= 0 or `divisor` == 0).
    Fraction {
        of: &'static Amount,
        divisor: u8,
        round_up: bool,
    },
    /// "The greatest [stat] among [objects]": the largest of the objects' current power,
    /// toughness or mana value, or 0 when there are none. Like [`Amount::Power`], a negative
    /// greatest power is read as it is and becomes 0 only where it sizes an effect
    /// ([CR 107.1b]), so a comparison sees it. Fungal Sprouting, Abzan Monument and Accelerated
    /// Mutation read it.
    ///
    /// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
    Greatest(Stat, &'static Objects),
    /// "The least [stat] among [objects]", read as [`Amount::Greatest`] is. Wretched Banquet's "if
    /// it has the least power or is tied for least power" asks for a power of at most this.
    Least(Stat, &'static Objects),
    /// "The number of different [quality] among [objects]": each value counted once, however
    /// many of the objects have it ([`Quality`] says what each one counts). Tribal Flames'
    /// domain counts basic land types, Tarmogoyf card types, coven ([CR 207.2c], an ability
    /// word) powers, Field of the Dead names, and Dominaria's "colors among" colors.
    ///
    /// [CR 207.2c]: https://yawgatog.com/resources/magic-rules/#R2072c
    Distinct(Quality, &'static Objects),
    /// "The number of cards that share a mana value with at least one other card of [objects]":
    /// each object whose mana value ([CR 202.3]) equals another one's counts once, so mana values
    /// 2, 2, 2, 3, 4 give three and an empty group gives zero. X in a mana cost is 0 outside the
    /// stack ([CR 202.3e]). Vault 21: House Gambit.
    ///
    /// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    MatchingManaValues(&'static Objects),
    /// "The number of abilities from among [keywords] found among [objects]": each of the listed
    /// keywords once, however many of the objects have it. A "hexproof from [quality]" is found
    /// as hexproof, once for all of them ([CR 702.11e]): "Any effect that looks for a card with
    /// hexproof will find a card with a “hexproof from [quality]” ability." Odric, Blood-Cursed.
    ///
    /// [CR 702.11e]: https://yawgatog.com/resources/magic-rules/#R70211e
    AbilitiesAmong(Keywords, &'static Objects),
    /// "Its power", or of several objects, their total power. A power below zero counts as it
    /// is until the result is used (CR 107.1b).
    Power(Objects),
    /// "Its base power": the power of [`crate::StatValue::BasePower`], of the one object an amount
    /// is read for in turn ([`Amount::OfEach`], [`Objects::Each`]), of the ability's own source
    /// ([`Objects::This`]) or of what the ability triggered on ([`Objects::TriggeredOn`]). Either of
    /// the last two is read as it last existed once it has left the battlefield (see CR 608.2h),
    /// from the same snapshot as its [`Amount::Power`]. Jason Bright, Glowing Prophet compares the
    /// two.
    BasePower(Objects),
    /// "Its toughness", or their total toughness.
    Toughness(Objects),
    /// "Its mana value" ([CR 202.3]): "The mana value of an object is a number equal to the total
    /// amount of mana in its mana cost, regardless of color." Or their total mana value.
    /// A target this effect has already moved is read as it last was in its previous zone
    /// (CR 608.2h). X in a mana cost counts as zero outside the stack (CR 202.3e).
    ///
    /// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
    ManaValue(Objects),
    /// "The number of [kind] counters on [objects]".
    Counters(Objects, CounterKind),
    /// "The number of counters on [objects]": those of every kind together ([CR 122.1]): "A
    /// counter is a marker placed on an object or player that modifies its characteristics
    /// and/or interacts with a rule, ability, or effect." Cheering Crowd adds {C} "for each
    /// counter on it", and Spider-Man Noir surveils "the number of counters on it".
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    AllCounters(&'static Objects),
    /// "The number of counters on [players]": those of every kind together ([CR 122.1]).
    /// "Counters among players and permanents" adds [`Amount::AllCounters`] of the permanents
    /// that count. Lumbering Megasloth.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    AllPlayerCounters(Players),
    /// "The number of unlocked doors among [permanents]": a door is a half of a Room
    /// ([CR 709.5j]), "A door is a half of that permanent.", so a Room with both doors unlocked
    /// counts two and anything that is no Room counts none. Rampaging Soulrager and Misty Salon
    /// read it of the Rooms you control.
    ///
    /// [CR 709.5j]: https://yawgatog.com/resources/magic-rules/#R7095j
    UnlockedDoors(&'static Objects),
    /// "Your life total", "their life total" ([CR 119.1]): "Each player begins the game with a
    /// starting life total of 20." Of several players, their total.
    ///
    /// [CR 119.1]: https://yawgatog.com/resources/magic-rules/#R1191
    Life(Players),
    /// The last life total noted for each of these permanents (see CR 607.2).
    NotedLifeTotal(Objects),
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
    /// The most any of the players has of an amount, as "an opponent controls more lands
    /// than you" holds the most lands any opponent controls against yours. The amount is
    /// read for each of them in your place: its "you" is that player. Zero with no such
    /// player.
    Most(Players, &'static Amount),
    /// "For each other spell that was cast before it this turn", storm's count ([CR 702.40a]):
    /// "When you cast this spell, copy it for each other spell that was cast before it this
    /// turn." Every player's spells count. It is read as a "when you cast" ability triggers
    /// and kept with the trigger, since spells cast after the ability triggered are not
    /// before the spell; in any other ability it is 0. Kept only in a game with a card that
    /// reads it, as [`Amount::SpellsCast`] is.
    ///
    /// [CR 702.40a]: https://yawgatog.com/resources/magic-rules/#R70240a
    SpellsCastBefore,
    /// "For each other instant and sorcery spell you've cast before it this turn" (Thousand-Year
    /// Storm): the instant and sorcery spells the ability's controller cast this turn before the
    /// spell whose casting triggered it. Their spells that were countered count, and copies don't
    /// ([CR 707.10]): "a copy of a spell isn’t cast". It is read and kept as
    /// [`Amount::SpellsCastBefore`] is.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    YourInstantsAndSorceriesCastBefore,
    /// "The number of instant and sorcery spells cast before that spell this turn" (Sentinel
    /// Tower): [`Amount::YourInstantsAndSorceriesCastBefore`] of every player's spells.
    InstantsAndSorceriesCastBefore,
    /// "The greatest amount of damage dealt by a source to a permanent or player this turn"
    /// (Impact Resonance): the most that one source, whoever controls it, dealt one of them at one
    /// time. What several sources or several recipients were dealt is never added together.
    GreatestDamageThisTurn,
    /// The number of times this ability has resolved this turn, counting this resolution.
    TimesResolvedThisTurn,
    /// The total number of counters of this kind the players have.
    PlayerCounters(Players, CounterKind),
    /// "The number of [players] who [condition]", or "for each opponent who lost life this
    /// turn": how many of the players the condition holds for, each read in the place of
    /// "you", as [`Amount::Most`] reads its amount. Kaito, Bane of Nightmares draws a card for
    /// each opponent who lost life this turn
    /// ([`crate::Condition::LostLifeThisTurn`] of [`Players::You`]). Tymna the Weaver reads
    /// the same count with another condition: "the number of opponents that were dealt combat
    /// damage this turn". Of every player, with a condition on the number of cards in "your"
    /// graveyard, it is "each graveyard with seven or more cards in it": a graveyard that the
    /// players share counts once.
    PlayersWho(Players, &'static crate::Condition),
    /// "Your devotion to [color]" ([CR 700.5]): "A player's devotion to [color] is equal to the
    /// number of mana symbols of that color among the mana costs of permanents that player
    /// controls." Each symbol counts once if any of its colors is one of `colors`. The costs are
    /// the copiable ones (see CR 700.5a). Of several players, their total. Gray Merchant.
    ///
    /// [CR 700.5]: https://yawgatog.com/resources/magic-rules/#R7005
    Devotion { players: Players, colors: Colors },
    /// "The number of [color] mana symbols in the mana costs of [objects]" (chroma, an ability
    /// word: see CR 207.2c). A symbol counts once if it is any of `colors`, so a hybrid or a
    /// Phyrexian symbol of the color counts (see CR 107.4e and CR 107.4f). An object with no mana
    /// cost, such as a land or most tokens, has none (see CR 202.1b). An effect that raises
    /// devotion does not change it. Of [`Objects::TriggeredOn`] it is "that many" of a spell "with
    /// one or more blue mana symbols in its mana cost" ([`crate::Filter::with_mana_symbol`]). Primalcrux.
    ManaSymbols { objects: Objects, colors: Colors },
    /// One of two amounts: `then` while the condition holds, else `otherwise`, as "Add {C}. If a
    /// card is exiled with Ugin's Labyrinth, add {C}{C} instead." makes two colorless mana or
    /// one. Gemstone Caverns, Incubation Druid and Ilysian Caryatid make mana this way.
    If {
        condition: &'static crate::Condition,
        then: &'static Amount,
        otherwise: &'static Amount,
    },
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
    /// of mana were spent to activate this ability" asks: [`Amount::ColorsSpent`] of the activated
    /// ability that reads it. Colorless is no color. A copy of the ability was put on the stack
    /// and not activated, so it reads 0. Only an ability with no X reads it, because the ability's
    /// stack entry keeps the colors where it would keep X. Paragon of Modernity.
    ActivationColorsSpent,
    /// "Each mana from [a subtype] spent to activate this ability": how much of it permanents of
    /// that subtype made, a Treasure sacrificed for its mana among them
    /// ([`crate::Condition::ActivationSpentFrom`] asks whether any did). Unlike
    /// [`Amount::ManaSpentFrom`], it is never what cast the permanent. A copy of the ability was
    /// not activated, so it reads 0. Only an ability with no X that reads nothing else of its
    /// activation's mana may have it, because the ability's stack entry keeps the number where it
    /// would keep X. Mr. House, President and CEO.
    ActivationManaFrom(crate::Subtype),
    /// "The number of colors of mana spent to cast [that spell]": [`Amount::ColorsSpent`] of the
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
    /// "Three or more mana from creatures was spent to cast it": [`Amount::ManaSpentFrom`] of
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
    /// [`Amount::ManaSpentFrom`] of snow permanents, read of the object itself alone, on the stack or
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
    /// "For each {U}{U}" is half of it, rounded down ([`Amount::DividedBy`]). An enters
    /// trigger keeps the number as it triggers, since what was spent never changes
    /// ([CR 608.2h]).
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    ColorSpent(Objects, crate::ManaColor),
    /// "For each {B} or {R} spent this way": how much mana of any of these colors was spent to
    /// pay the permanent's cumulative upkeep, carried on a [`crate::TriggerEvent::CumulativeUpkeepPaid`]
    /// trigger. Balduvian Fallen.
    UpkeepManaSpent(crate::Colors),
    /// The nonnegative value of `of` divided by `by`, rounded down.
    DividedBy { of: &'static Amount, by: u8 },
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
    /// "X +1/+1 counters on it, where X is [amount]", of a permanent whose spell's own ability
    /// found the amount as it resolved ([`crate::KeywordEffect::NoteNumberOnSpell`]). It reads the
    /// number noted, and the amount in it only says in words what that was. It is 0 for a
    /// permanent that was not cast, a copy of the spell among them. Naya Soulbeast.
    NotedOnSpell(&'static Amount),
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
    /// "The amount of damage dealt to it this turn": all of it, combat damage or not, added up as
    /// it was dealt. Damage that was prevented is none, and what became of the damage doesn't
    /// matter: some was dealt as counters, removed by regeneration, or dealt before the permanent
    /// was a creature. Of [`Objects::This`], which is read as it last existed once it has left
    /// ([CR 608.2h]): "the effect uses the object's last known information." Tangled Colony. Or of a
    /// target, "the damage already dealt to it this turn", 0 of one that is illegal. Whipkeeper.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    DamageTakenThisTurn(&'static Objects),
    /// "[For] each time it regenerated this turn": how often its destruction was replaced by
    /// regenerating it, whatever made the shields, and not how many shields it was given
    /// ([CR 701.19a]): "The next time [permanent] would be destroyed this turn, instead remove all
    /// damage marked on it and its controller taps it." Of [`Objects::This`], also once it has left
    /// (see CR 608.2h). Spiny Starfish.
    ///
    /// [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a
    TimesRegeneratedThisTurn(&'static Objects),
    /// "The amount of damage dealt to [victim] this turn by sources [by] controlled": actual
    /// damage left after replacement and prevention, attributed to whoever controlled each source
    /// as it dealt the damage, and kept once `victim` has left ([CR 608.2h]). Grothama,
    /// All-Devouring.
    DamageTakenFromThisTurn {
        victim: &'static Objects,
        by: Players,
    },
    /// "[Damage this] has dealt this turn": total damage actually dealt by this identity this turn,
    /// to all recipients ([CR 120.1]): "An object that deals damage is the source of that damage."
    /// Prevented damage is none, and a permanent that returned is another source (see CR 400.7).
    /// Of [`Objects::This`] alone, also once it has left. Chandra, Fire of Kaladesh.
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    DamageBySourceThisTurn(Objects),
    /// "The number of times this permanent was declared as an attacker this turn." A static ability
    /// that raises "each creature" reads it of [`Objects::Those`], each permanent it affects, and
    /// counts attacks made before the ability's source entered. A permanent put onto the
    /// battlefield attacking was not declared ([CR 508.4]): "for the purposes of trigger events
    /// and effects, they never "attacked."" A change of controller keeps the number, and a
    /// permanent that leaves and returns is a new object with none. Moraug, Fury of Akoum.
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    AttacksThisTurn(Objects),
    /// "Note the mana value of each card as it's put into exile", and "the greatest number noted for
    /// it this turn": 0 before a note. Of [`Objects::This`] in a static ability. Bell Borca.
    GreatestExiledThisTurn(Objects),
    /// "The number of creatures in [player]'s party" ([CR 700.8]): "A player's party consists of
    /// up to one Cleric creature that player controls, up to one Rogue creature they control, up
    /// to one Warrior creature they control, and up to one Wizard creature they control." A
    /// creature with several of those types counts once, for the type that gives the largest
    /// party ([CR 700.8b]). Archpriest of Iona, Tazri, Beacon of Unity and Kabira Outrider read
    /// it.
    ///
    /// [CR 700.8]: https://yawgatog.com/resources/magic-rules/#R7008
    /// [CR 700.8b]: https://yawgatog.com/resources/magic-rules/#R7008b
    Party(Players),
    /// "The number of creatures [objects] devoured" ([CR 702.82b]): "Some objects have
    /// abilities that refer to the number of creatures the permanent devoured. “It devoured”
    /// means “sacrificed as a result of its devour ability as it entered the battlefield.”" A
    /// permanent that devoured nothing, or never had devour, reads 0. Hellkite Hatchling's "if
    /// it devoured a creature" compares it with 1, and Skullmulcher's "draw a card for each
    /// creature it devoured" counts it.
    ///
    /// [CR 702.82b]: https://yawgatog.com/resources/magic-rules/#R70282b
    Devoured(Objects),
    /// "The number of [filter] [objects] devoured": [`Amount::Devoured`], of those that passed the
    /// filter as they were sacrificed (see CR 608.2h). Voracious Dragon counts its Goblins.
    DevouredMatching(Objects, &'static crate::Filter),
    /// "The number of times this creature has mutated": how many mutating creature spells have
    /// merged with the permanent, over or under it ([CR 702.140c]). The merged permanent is the
    /// object it was, so becoming a copy of something keeps the number, and a token that is a copy
    /// of it has none. Of [`Objects::This`] alone, which is read as it last existed once it has
    /// left (see CR 608.2h). Porcuparrot and Insatiable Hemophage. A "whenever this creature
    /// mutates" trigger carries the number too, for [`crate::TargetSpec::up_to_carried`].
    ///
    /// [CR 702.140c]: https://yawgatog.com/resources/magic-rules/#R702140c
    TimesMutated(Objects),
    /// The fewest any of the players has of an amount, the mirror of [`Amount::Most`]: the
    /// amount is read for each of them in your place. Shelldock Isle's "if a library has
    /// twenty or fewer cards in it" holds the smallest library against twenty, and
    /// Bloodghast's "as long as an opponent has 10 or less life" holds the lowest life total
    /// among its controller's opponents against ten. Zero with no such player.
    Fewest(Players, &'static Amount),
    /// "The number of [players] who have more [amount] than you": each player's amount is read
    /// in your place and compared with your own. Unlike [`Amount::PlayersWho`], "you" stays
    /// you: "for each opponent who has more cards in their hand than you".
    PlayersWithMore(Players, &'static Amount),
    /// [`Amount::PlayersWithMore`] by at least this many: "the number of players who control at
    /// least two more lands than you". Surveyor's Scope.
    PlayersWithAtLeastMore(Players, u8, &'static Amount),
    /// "Your speed" ([CR 702.179f]): "If that player has no speed, their speed is 0 for the
    /// purpose of an effect that refers to speed." Of several players, their total. Walking
    /// Sarcophagus's max speed compares it with 4, and Point the Way and Samut, the Driving
    /// Force read it.
    ///
    /// [CR 702.179f]: https://yawgatog.com/resources/magic-rules/#R702179f
    Speed(Players),
    /// "The number of differently named dungeons you've completed" ([CR 309.7]): "A player
    /// completes a dungeon as that dungeon card is removed from the game." A dungeon completed
    /// twice counts once, and those completed before the amount was first asked for count too. Of
    /// several players, their total. The emblem of Ellywick Tumblestrum reads it.
    ///
    /// [CR 309.7]: https://yawgatog.com/resources/magic-rules/#R3097
    CompletedDungeonsDistinct(Players),
    /// "The number of players in the game" ([CR 102.1]), of [`Players::EachPlayer`]: a player
    /// who has left the game is not counted.
    ///
    /// [CR 102.1]: https://yawgatog.com/resources/magic-rules/#R1021
    PlayerCount(Players),
    /// Number of players who lost this game: "for each player who has lost the game."
    /// ([CR 104.3]): "There are several ways to lose the game." Counts every player who lost the
    /// game since it began, whether by a state-based action, an effect, or concession, including
    /// players who lost before this permanent entered the battlefield, and excluding any other
    /// departure. Rampant Frogantua.
    ///
    /// [CR 104.3]: https://yawgatog.com/resources/magic-rules/#R1043
    PlayersLost,
    /// "Your starting life total" ([CR 103.4]): "Each player begins the game with a starting life
    /// total of 20." In a Commander game it is 40. Of several players, their total. The Endstone's
    /// "half your starting life total, rounded up" reads it.
    ///
    /// [CR 103.4]: https://yawgatog.com/resources/magic-rules/#R1034
    StartingLife(Players),
    /// "Each time you've cast your commander from the command zone this game", counting the casts of
    /// both of a player's commanders ([CR 903.8]) and those of a commander that has left the zone
    /// since or was countered. Of several players, their total. Commander's Insight, Thunderclap Drake.
    ///
    /// [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038
    CommanderCasts(Players),
    /// "The number of times it's been cast from the command zone this game": of these commanders
    /// alone, wherever each is now. An object that is no commander has none. Study Hall.
    CastsOfCommander(Objects),
    /// "The number of colors in your commanders' color identity" ([CR 903.4]), of both commanders
    /// together. Of several players, their total. A cost of life for it can't be paid by a player
    /// with no commander ([CR 903.4f]): "that quality is undefined". War Room.
    ///
    /// [CR 903.4]: https://yawgatog.com/resources/magic-rules/#R9034
    /// [CR 903.4f]: https://yawgatog.com/resources/magic-rules/#R9034f
    IdentityColors(Players),
    /// "The greatest mana value among your commanders" ([CR 903.3]): the largest current mana
    /// value among the commanders those players own in any zone, both partners included, and even
    /// while another player controls one. Zero if they have no commander. Tangleweave Armor.
    ///
    /// [CR 903.3]: https://yawgatog.com/resources/magic-rules/#R9033
    GreatestCommanderManaValue(Players),
    /// "The number of [tally] [players] [span]", summed over the players: how much of
    /// something happened this turn, last turn or this game for each of them. Silversmote
    /// Ghoul's "you gained 3 or more life this turn", Afflicted Deserter's "no spells were cast
    /// last turn" (of every player), Enterprising Scallywag's "you descended this turn". A tally
    /// kept only as yes or no ([`Tally::is_flag`]) may only be compared with 0 or 1, and only
    /// [`Tally::SpellsCast`] and [`Tally::CombatVictimsByName`] are kept for
    /// [`Span::ThisGame`]. Kept only in a game with a card
    /// that reads it (`vellum_kernel`'s tally places).
    Tally(Players, Tally, Span),
    /// "The number of colors of [objects]" ([CR 105.2]): "An object can be one or more of the
    /// five colors, or it can be no color at all." Each of the five colors counts once for
    /// each object that has it, so a colorless object adds nothing, and of several objects it is
    /// their total. A spell that has left the stack is read as it last was there (CR 608.2h),
    /// as [`Amount::ManaValue`] is. Ancient Cornucopia's "gain 1 life for each of that spell's
    /// colors" reads it of the spell cast; Blessing of the Nephilim's "+1/+1 for each of its
    /// colors" and Civic Saber's of the equipped creature.
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    ColorsOf(Objects),
    /// "For each of the chosen colors it is": [`Amount::ColorsOf`] of the chosen ones alone.
    ChosenColorsOf(Objects),
    /// "[Object]'s total toxic value" ([CR 702.164b]): "A creature’s total toxic value is the sum
    /// of all N values of toxic abilities that creature has." Zero without toxic, and of several
    /// objects it is their total. It is read as the effect applies, of the permanents that an
    /// instruction before chose or that a filter accepts: Goliath Hatchery's "draw cards equal
    /// to its total toxic value".
    ///
    /// [CR 702.164b]: https://yawgatog.com/resources/magic-rules/#R702164b
    TotalToxic(Objects),
    /// "The number of creature types of [objects]", as "+1/+1 for each of its creature types"
    /// counts them ([CR 205.3m]): "Creatures and kindreds share their lists of subtypes; these
    /// subtypes are called creature types." An object that is every creature type has all of
    /// them, and of several objects it is their total. In a static ability's change,
    /// [`Objects::Those`] is each permanent the ability affects, as it is in
    /// [`Amount::ManaValue`]. Diligent Zookeeper reads it.
    ///
    /// [CR 205.3m]: https://yawgatog.com/resources/magic-rules/#R2053m
    CreatureTypesOf(Objects),
    /// "For each creature type noted for [the permanent]": how many types were noted for it
    /// ([`crate::ChoiceEffect::NoteUnnotedTypeOf`]), each once. A copy of it has none of them. The
    /// check takes only a target.
    NotedTypes(Objects),
    /// "For each supertype, card type, and subtype it has": how many different words the type
    /// line of the object has as the layers leave it ([CR 205.1]): "The type line is printed
    /// directly below the illustration. It contains the card’s card type(s). It also contains
    /// the card’s subtype(s) and supertype(s), if applicable." Subtypes of every card type count,
    /// and an object that is every creature type has all of them. Being a token or a copy is
    /// none of the three. Of several objects it is their total. It is read only of a target, as
    /// the effect applies (CR 608.2h). Embiggen reads it.
    ///
    /// [CR 205.1]: https://yawgatog.com/resources/magic-rules/#R2051
    TypeWordCount(Objects),
    /// "[amount], to a maximum of [n]": the amount, or `n` when the amount is larger. Diligent
    /// Zookeeper's "for each of its creature types, to a maximum of 10" reads it.
    AtMost(u8, &'static Amount),
    /// This recipient's announced share of a total divided among the targets of `spec`
    /// ([CR 601.2d]): "If the spell requires the player to divide or distribute an effect
    /// (such as damage or counters) among one or more targets, the player announces the
    /// division. Each of these targets must receive at least one of whatever is being divided."
    /// Legal only as the `amount` of [`crate::Effect::DealDamage`] or the `count` of
    /// [`crate::Effect::AddCounters`] whose recipients are the targets of `spec`. Fury, Fire //
    /// Ice, Rolling Thunder, Elven Rite and Abzan Charm divide damage or counters this way.
    ///
    /// [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d
    Divided { spec: SpecIx, total: DividedTotal },
    /// The total divided evenly, rounded down, among the targets of `spec` that are still legal as
    /// the effect resolves, as Fireball's "deals X damage divided evenly, rounded down, among any
    /// number of targets" says. No division is announced, unlike [`Amount::Divided`], since there is
    /// no choice to make. Zero with no legal target.
    DividedEvenly { spec: SpecIx, total: DividedTotal },
    /// The number of distinct opponents you attacked with a creature this combat, read from
    /// an attack trigger's recorded count ([CR 702.121a]): "Whenever this creature attacks, it
    /// gets +1/+1 until end of turn for each opponent you attacked with a creature this
    /// combat." Deputized Protester and Adriana, Captain of the Guard read it through melee, and
    /// Custodi Soulcaller as "the number of players you attacked this combat".
    ///
    /// [CR 702.121a]: https://yawgatog.com/resources/magic-rules/#R702121a
    PlayersAttacked,
    /// "If it was crewed by exactly two creatures": how many creatures were tapped to pay the cost of
    /// the crew ability whose resolution made this Vehicle become crewed ([CR 702.122c]): "A Vehicle
    /// is 'crewed by' a creature if that creature was tapped to pay the cost to activate that
    /// Vehicle's crew ability." Read by a trigger on becoming crewed, which records the number. The
    /// creatures of the turn's other crew abilities don't count, as they do for
    /// [`Amount::CrewersThisTurn`]. Mighty Servant of Leuk-o.
    ///
    /// [CR 702.122c]: https://yawgatog.com/resources/magic-rules/#R702122c
    CrewPaymentCount,
    /// "Your unspent mana": how much mana is in the players' pools, of every kind and whatever
    /// restricts it ([CR 106.4]): "it can stay in the player's mana pool as unspent mana."
    ///
    /// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
    UnspentMana(Players),
    /// [`Amount::UnspentMana`] of one color: "+1/+1 for each unspent green mana you have".
    UnspentManaOf(Players, crate::ManaColor),
    /// "The excess damage dealt [to these permanents] this way": how much more than lethal
    /// damage the last instruction of this effect that dealt damage dealt to each of them, in all
    /// ([CR 120.10]): "If those sources together dealt an amount of damage to a creature greater
    /// than lethal damage, excess damage equal to the difference was dealt to that creature."
    /// Damage already marked on a creature counts toward lethal damage, and one damage is lethal
    /// from a source with deathtouch ([CR 120.4a]). Razor Rings reads it of its target, and The
    /// Last Agni Kai of the second of the two creatures that fought.
    ///
    /// [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010
    /// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
    ExcessDamage(Objects),
    /// "The greatest number of [objects] that have a creature type in common": the size of the
    /// largest set of them that share one creature type, or 0 with no object that has one. An
    /// object with every creature type is in each set ([CR 702.73a]): "This object is every
    /// creature type." White Lotus Tile reads it of the creatures you control.
    ///
    /// [CR 702.73a]: https://yawgatog.com/resources/magic-rules/#R70273a
    GreatestSharingCreatureType(&'static Objects),
    /// "The number of times you chose a mode for that spell": how many modes were chosen for the
    /// spell whose casting triggered this ability, kept as the ability triggers, so a spell that
    /// has since left the stack changes nothing ([CR 700.2d]): "If a particular mode is chosen
    /// multiple times, the spell is treated as if that mode appeared that many times in
    /// sequence", so each time counts. Zero for a spell with no modes. Read only where the
    /// ability says "choose up to X" by it ([`crate::ModeCount::up_to`]), as Riku of Many Paths
    /// does.
    ///
    /// [CR 700.2d]: https://yawgatog.com/resources/magic-rules/#R7002d
    ModesChosen,
    /// "X" of the spell whose casting triggered this ability: the X announced for that spell
    /// ([CR 107.3a]), and not one of the ability's own, which has no {X} in a cost. It is read as
    /// the ability resolves, so doubling the spell's X first counts. A spell that has left the
    /// stack without resolving is read as it last was there ([CR 608.2h]): "the effect uses the
    /// object's last known information." It is the value of X and not what was paid for it, so a
    /// spell with {X}{X} in its cost says its X once. Zero for a spell cast without paying its mana
    /// cost ([CR 107.3b]). Legal only in an ability that triggers as a spell is cast. Nev, the
    /// Practical Dean and Brass Infiniscope read it.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    /// [CR 107.3b]: https://yawgatog.com/resources/magic-rules/#R1073b
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    TriggeringX,
    /// Number of targets of the spell at the triggering event ([CR 115.1]). Read as the ability
    /// resolves, using the spell's target list on the stack or as it last existed before leaving
    /// without resolving ([CR 608.2h]). Legal only in an ability that triggers as a spell is cast.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    TriggeringTargets,
    /// "The number of colors among permanents you control and spells you've cast this turn": each
    /// of the five colors once, whether permanents, spells or both have it ([CR 105.2]). The
    /// permanents are those you control as the amount is read. Each spell has the colors it had as
    /// it became cast ([CR 601.2i]): "the spell becomes cast." So one that was countered counts, as
    /// does the resolving spell that asks, and a copy of a spell never does ([CR 707.10]): "a copy
    /// of a spell isn't cast". First Family.
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    PermanentAndSpellColorsThisTurn,
    /// An amount found for each permanent an instruction puts counters on, which is
    /// [`Objects::Each`] in it: "for each creature you control with power greater than that
    /// creature's base power, put a number of +1/+1 counters on that creature equal to the
    /// difference". Every permanent's amount is read before the first counter is put
    /// ([CR 608.2h]): "the answer is determined only once, when the effect is applied." Legal only
    /// as the whole `count` of [`crate::Effect::AddCounters`].
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    OfEach(&'static Amount),
    /// The number chosen earlier in this resolution ([`crate::Effect::ChooseValue`] of
    /// [`crate::ChosenKind::Number`]; [CR 608.2d]), or else the number the source chose as it
    /// entered ([CR 614.12a]). Zero if none was chosen.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    ChosenNumber,
    /// "[The damage] it has dealt to that player this turn": how much damage, combat damage or
    /// not, the source of the ability has dealt to these players this turn, added up as it was
    /// dealt ([CR 120.1]): "An object that deals damage is the source of that damage." Damage
    /// that was prevented is none. A permanent that left and returned is another source (see
    /// CR 400.7), and one that has left since still dealt what it dealt. Vessel of the
    /// All-Consuming.
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    DamageDealtByThisToPlayerThisTurn(Players),
    /// "[amount] as you cast this spell": the amount as it was when this spell became cast
    /// ([CR 601.2i]): "the spell becomes cast." Its costs were paid by then, and nothing that
    /// happens later changes the number. A copy of the spell was never cast, so it reads 0
    /// ([CR 707.10]): "a copy of a spell isn't cast". Only a spell's own ability asks it, as
    /// [`crate::Condition::AsCast`] is asked. Lethal Exploit reads it of the modified creatures
    /// you control.
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    AsCast(&'static Amount),
    /// "Each [permanent] that was attached to it": how many permanents the filter accepts were
    /// attached to the permanent whose death the ability triggered on, counted just before it
    /// left the battlefield ([CR 603.10a]): "Some zone-change triggers look back in time." So an Aura counts that was destroyed with the creature or has gone to a
    /// graveyard since, and "you controlled" is who controlled it then. The filter is read for
    /// the ability's controller. Legal only in a "dies" trigger that triggers once for each
    /// permanent, which may count one kind of attached permanent. Hateful Eidolon.
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    WereAttached(&'static crate::Filter),
    /// "The number of [permanents] you control" of a "dies" trigger, counted just before the
    /// permanent left, so it and whatever left with it count ([CR 603.10a]). The filter is read
    /// for the ability's controller. Legal only where [`Amount::WereAttached`] is. Kodama of the
    /// Center Tree.
    ///
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    WerePermanents(&'static crate::Filter),
    /// "Each point of bushido it has" ([CR 702.45a]): the N of each bushido ability of these
    /// permanents, added up. Takeno, Samurai General.
    ///
    /// [CR 702.45a]: https://yawgatog.com/resources/magic-rules/#R70245a
    BushidoPoints(&'static Objects),
    /// The number of nontoken permanents the preceding instruction exiled. Token status is
    /// read from the permanent as it left (CR 608.2h). A merged permanent counts once if its
    /// top component is a card (CR 731.2d).
    NontokensExiledThisWay,
    /// "Highest mana value among cards moved together in the triggering batch": "the greatest
    /// mana value among those cards", of a "one or more cards leave your graveyard" trigger.
    /// Each mana value is read as the card was in the graveyard (CR 603.10a) and the greatest
    /// is carried by the trigger, so a card that has moved on since still counts.
    GreatestMovedManaValue,
    /// "For each past vote": how many votes the option at this place got in the vote whose
    /// instructions are being carried out ([`crate::ChoiceEffect::Vote`]). Legal only there.
    Votes(u8),
    /// "That many", "for each vote they received": how many votes went to [`crate::Players::ThatPlayer`]
    /// in a vote for players, or to [`crate::Objects::Each`] in a vote for objects. Legal only in what
    /// follows a [`crate::ChoiceEffect::SecretVoteForPlayers`], for a player at a time, or a
    /// [`crate::ChoiceEffect::SecretVoteForCreatures`], for a creature at a time.
    VotesReceived,
    /// "That player's life total as this turn began"
    /// ([CR 119.3](https://yawgatog.com/resources/magic-rules/#R1193)), summed over the players:
    /// recorded before the untap step, only in a game with a card that reads it, and still there
    /// for a player who has since left. Sengir, the Dark Baron.
    LifeAsTurnBegan(Players),
    /// "How many untapped lands that player controlled as this turn began", summed over the
    /// players: counted before anything untaps, only in a game with a card that reads it. Power
    /// Surge.
    UntappedLandsAsTurnBegan(Players),
    /// "Lands that player has played this turn"
    /// ([CR 305.2a](https://yawgatog.com/resources/magic-rules/#R3052a)), summed over the
    /// players. A land put onto the battlefield was not played. Fastbond.
    LandsPlayedThisTurn(Players),
}
