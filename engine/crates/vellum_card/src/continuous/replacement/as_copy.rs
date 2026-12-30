//! Replacements that have a permanent enter as a copy of another object.

use super::{Replacement, Rewrite};
use crate::ability::CounterKeyword;
use crate::characteristics::Keywords;
use crate::continuous::Duration;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::{AbilityIx, ExceptIx};
use crate::{Amount, CounterKind};

impl Replacement {
    /// "You may have this enter as a copy of any [permanent the filter accepts] on the
    /// battlefield", "except [the exception at `except` of the face's list]"
    /// ([CR 707.9]): "Copy effects may include modifications or exceptions to the copying
    /// process." It becomes a copy as it enters ([CR 707.5]): "It doesn't enter the
    /// battlefield, and then become a copy of that permanent." Such an effect is applied
    /// before the other replacements of entering ([CR 616.1c]): "If any of the replacement
    /// and/or prevention effects would cause an object to become a copy of another object as
    /// it enters the battlefield, one of them must be chosen." The permanent is chosen, not
    /// targeted ([CR 115.10a]): "Unless that object or player is identified by the word
    /// 'target' in the text of that spell or ability, or the rule for that keyword ability,
    /// it's not a target." Its controller may choose none.
    ///
    /// [CR 707.9]: https://yawgatog.com/resources/magic-rules/#R7079
    /// [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075
    /// [CR 616.1c]: https://yawgatog.com/resources/magic-rules/#R6161c
    /// [CR 115.10a]: https://yawgatog.com/resources/magic-rules/#R11510a
    pub const fn enter_as_copy(of: &'static Filter, except: Option<ExceptIx>) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopy {
            of,
            zone: Zone::Battlefield,
            tapped: false,
            except,
            when_you_do: None,
            duration: Duration::Indefinite,
            type_counters: &[],
        })
    }

    /// "You may have this enter as a copy of any [permanent the filter accepts] on the battlefield,
    /// except it enters with a [`counter`] counter on it if [the permanent passes `if_copied`]", as
    /// "if you control that creature" ([CR 707.9e]): "Some replacement effects that generate copy
    /// effects include an exception that's an additional effect rather than a modification of the
    /// affected object's characteristics. If another copy effect is applied to that object after
    /// applying the copy effect with that exception, the exception's effect doesn't happen." The
    /// counter is put on it as it enters, so what changes how many counters a permanent enters with
    /// applies to it, and it is no part of what a copy of the permanent copies. The rules are
    /// otherwise those of [`Replacement::enter_as_copy`]. Undercover Operative.
    ///
    /// [CR 707.9e]: https://yawgatog.com/resources/magic-rules/#R7079e
    pub const fn enter_as_copy_with_counter(
        of: &'static Filter,
        counter: CounterKind,
        if_copied: &'static Filter,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopyWithCounter {
            of,
            counter,
            if_copied,
        })
    }

    /// "You may have this enter as a copy of any [permanent the filter accepts] on the battlefield,
    /// except it has [a keyword such as vanishing 3] if that permanent doesn't have [the keyword]"
    /// ([CR 707.9a]): "Some copy effects cause the copy to gain an ability as part of the copying
    /// process. This ability becomes part of the copiable values for the copy, along with any other
    /// abilities that were copied." The exception at `except` of the face's list gives the
    /// keyword's abilities. The permanent copied is asked about `unless` as it is chosen, for the
    /// abilities it has then: one that an effect gave it counts, and one it lost does not. The rules
    /// are otherwise those of [`Replacement::enter_as_copy`]. Flesh Duplicate.
    ///
    /// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
    pub const fn enter_as_copy_gaining(
        of: &'static Filter,
        except: ExceptIx,
        unless: CounterKeyword,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopyGaining { of, except, unless })
    }

    /// "You may have this enter as a copy of [a card `of` accepts] in a graveyard. If you do, it gains
    /// [`keywords`] until end of turn." The rules are those of
    /// [`Replacement::enter_as_copy_of_card`]. The keywords are part of how it enters, so nobody can
    /// respond before it has them, but they are an effect of their own and no copiable value ([CR
    /// 707.2]), so a copy of this permanent does not have them. If its controller declines, it enters
    /// as itself and gains nothing. The Fourteenth Doctor.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    pub const fn enter_as_copy_then_gain(of: &'static Filter, keywords: Keywords) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopyThenGain {
            of,
            zone: Zone::Graveyard,
            keywords,
        })
    }

    /// "You may have this enter as a copy of any [permanent the filter accepts] on the
    /// battlefield, except it enters with [`count`] additional [`kind`] counters on it", as
    /// "X additional +1/+1 counters": the X the spell was cast with, or 0 if none was cast
    /// ([CR 107.3m]): "the value of X for that ability is the same as the value of X for that
    /// spell". To the abilities of the permanent copied X is 0, as Altered Ego's ruling
    /// says. The counters are an
    /// additional effect, no copiable value ([CR 707.9e]): "Some replacement effects that
    /// generate copy effects include an exception that's an additional effect rather than a
    /// modification of the affected object's characteristics." One whose controller copies
    /// nothing gets none. The rules are otherwise those of [`Replacement::enter_as_copy`].
    /// `count` is [`Amount::X`] or [`Amount::Fixed`].
    ///
    /// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
    /// [CR 707.9e]: https://yawgatog.com/resources/magic-rules/#R7079e
    pub const fn enter_as_copy_with_counters(
        of: &'static Filter,
        kind: CounterKind,
        count: &'static Amount,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopyWithCounters { of, kind, count })
    }

    /// [`Replacement::enter_as_copy`], and "if you do, it enters with additional counters on it equal
    /// to the same number and kinds of counters the copied permanent has on it". They are the
    /// counters that permanent has as it is chosen, before this one enters. They are no copiable
    /// values, and are added to those the copy enters with by itself, such as a planeswalker's
    /// loyalty. What changes how many counters a permanent enters with applies to them. Another
    /// copy effect applied after this one takes them away ([CR 707.9e]). (Dominion Saboteur)
    ///
    /// [CR 707.9e]: https://yawgatog.com/resources/magic-rules/#R7079e
    pub const fn enter_as_copy_with_its_counters(
        of: &'static Filter,
        except: Option<ExceptIx>,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopyWithCopiedCounters { of, except })
    }

    /// "As this enters, you may exile two [cards the filter accepts] from graveyards. If you do, it
    /// enters as a copy of one of those cards with a number of additional +1/+1 counters on it equal
    /// to the power of the other card" ([CR 614.12a]): "If a replacement effect that modifies how a
    /// permanent enters the battlefield requires a choice, that choice is made before the permanent
    /// enters the battlefield." The two may lie in any players' graveyards, and neither is the
    /// permanent itself or an object that enters with it ([CR 614.13a]): "You can't choose the object
    /// that will become that permanent or any other object entering or leaving any zone at the same
    /// time that object is entering." With fewer than two such cards nothing is asked. Which one it
    /// copies is chosen once both are in exile. A power below zero adds no counters. The copied
    /// card's own replacements of entering apply after this ([`Replacement::enter_as_copy`]). The
    /// Mimeoplasm.
    ///
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    /// [CR 614.13a]: https://yawgatog.com/resources/magic-rules/#R61413a
    pub const fn copy_one_exile_pair(filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::CopyOneExilePair { filter })
    }

    /// [`Replacement::enter_as_copy`] "except it enters with an additional [kind] counter on it
    /// if it's a [type]", one for each entry of `counters`: Spark Double's +1/+1 counter for a
    /// creature and loyalty counter for a planeswalker. The types are those of the permanent
    /// entering as the copy, as it would exist on the battlefield ([CR 614.12]), not those of
    /// the permanent copied. The counters are no copiable values ([CR 707.9e]).
    ///
    /// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
    /// [CR 707.9e]: https://yawgatog.com/resources/magic-rules/#R7079e
    pub const fn enter_as_copy_with_type_counters(
        of: &'static Filter,
        except: Option<ExceptIx>,
        counters: &'static [(CounterKind, crate::Types)],
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopy {
            of,
            zone: Zone::Battlefield,
            tapped: false,
            except,
            when_you_do: None,
            duration: Duration::Indefinite,
            type_counters: counters,
        })
    }

    /// "You may have this enter as a copy of any [card the filter accepts] in a graveyard",
    /// any player's, "except [the exception at `except`]. When you do, [the linked ability]".
    /// The rules are those of [`Replacement::enter_as_copy`], and the cards are the ones in
    /// the graveyards before the permanent enters. `when_you_do` names a reflexive ability of
    /// the same face, written with [`crate::Trigger::REFLEXIVE`], which triggers as the
    /// permanent enters as the copy ([CR 603.12]): "A resolving spell or ability may allow or
    /// instruct a player to take an action and create a triggered ability that triggers “when
    /// [a player] [does or doesn’t]” take that action". In it, "that card" is the copied card,
    /// [`crate::Objects::TriggeredOn`], which it finds only while that card is still in the
    /// graveyard. Superior Spider-Man.
    ///
    /// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
    pub const fn enter_as_copy_of_card(
        of: &'static Filter,
        except: Option<ExceptIx>,
        when_you_do: Option<AbilityIx>,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopy {
            of,
            zone: Zone::Graveyard,
            tapped: false,
            except,
            when_you_do,
            duration: Duration::Indefinite,
            type_counters: &[],
        })
    }

    /// "You may have this enter as a copy of a [card the filter accepts] in exile": may enter as a
    /// copy of a matching exiled card, whoever owns it and whatever exiled it. The rules are those of
    /// [`Replacement::enter_as_copy`], and the cards are the ones in exile before the permanent
    /// enters. It takes the card's copiable values, which counters are no part of ([CR 707.2]):
    /// "Other effects (including type-changing and text-changing effects), status, counters, and
    /// stickers are not copied." The Master, Formed Anew.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    pub const fn copy_from_exile(filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopy {
            of: filter,
            zone: Zone::Exile,
            tapped: false,
            except: None,
            when_you_do: None,
            duration: Duration::Indefinite,
            type_counters: &[],
        })
    }

    /// "As this enters, you may have it become a copy of any [permanent the filter accepts] on
    /// the battlefield until [the duration ends], except [the exception at `except`]". The rules
    /// are those of [`Replacement::enter_as_copy`]: it is the copy as it enters, so "any
    /// enters-the-battlefield triggered abilities of the copy will have a chance to trigger"
    /// ([CR 707.5]). When the duration ends it is what it was printed as, and keeps its counters
    /// and what is attached to it that still may be. A permanent that copies it meanwhile does
    /// not copy the duration (Cursed Mirror's ruling).
    ///
    /// [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075
    pub const fn become_copy_as_enters(
        of: &'static Filter,
        except: Option<ExceptIx>,
        duration: Duration,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopy {
            of,
            zone: Zone::Battlefield,
            tapped: false,
            except,
            when_you_do: None,
            duration,
            type_counters: &[],
        })
    }

    /// "As this enters, it becomes your choice of [forms]", each the exception at one of `forms`
    /// among the face's ([`crate::Face::excepts`]): "a 3/3 creature with flying" is a power and
    /// toughness and keywords. What it becomes is part of its copiable values ([CR 707.2]): "The
    /// copiable values are the values derived from the text printed on the object ... as modified
    /// by other copy effects, by its face-down status, and by “as . . . enters” and “as . . . is
    /// turned face up” abilities that set power and toughness (and may also set additional
    /// characteristics)." So a permanent that enters as a copy of it has the form it copies and
    /// then chooses one of its own: its power and toughness are the last chosen, and it has the
    /// keywords of both. The choice is made before it enters ([CR 614.12a]) and is not optional.
    /// Corrupted Shapeshifter.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    pub const fn enters_as_form(forms: &'static [ExceptIx]) -> Replacement {
        Replacement::this_enters(Rewrite::EntersAsForm(forms))
    }

    /// "As this enters, flip a coin. If the coin comes up heads, this enters as [the first form].
    /// If it comes up tails, this enters as [the second]", each the exception at that place among
    /// the face's. It is [`Replacement::enters_as_form`] with the coin in the place of the choice, so
    /// the form is part of its copiable values, and a permanent that enters as a copy of it flips a
    /// coin of its own. Only the face matters ([CR 705.2]): "No player wins or loses a coin flip for
    /// this kind of effect." Molten Sentry.
    ///
    /// [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
    pub const fn enters_as_flipped_form(forms: &'static [ExceptIx; 2]) -> Replacement {
        Replacement::this_enters(Rewrite::EntersAsFlippedForm(forms))
    }

    /// "You may have this enter tapped as a copy of any [card the filter accepts] in a
    /// graveyard", any player's, "except [the exception at `except`]". The rules are those of
    /// [`Replacement::enter_as_copy`]. It enters tapped only as a copy: one whose controller
    /// copies nothing enters as it otherwise would. Echoing Deeps.
    pub const fn enter_tapped_as_copy_of_card(
        of: &'static Filter,
        except: Option<ExceptIx>,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopy {
            of,
            zone: Zone::Graveyard,
            tapped: true,
            except,
            when_you_do: None,
            duration: Duration::Indefinite,
            type_counters: &[],
        })
    }
}

impl Rewrite {
    /// What a permanent may enter as a copy of, for a rewrite that has it enter as one.
    pub const fn copied(&self) -> Option<&'static Filter> {
        if let Rewrite::EnterAsCopy { of, .. }
        | Rewrite::EnterAsCopyWithCounter { of, .. }
        | Rewrite::EnterAsCopyGaining { of, .. }
        | Rewrite::EnterAsCopyThenGain { of, .. }
        | Rewrite::EnterAsCopyWithCounters { of, .. }
        | Rewrite::EnterAsCopyWithCopiedCounters { of, .. }
        | Rewrite::CopyOneExilePair { filter: of } = *self
        {
            Some(of)
        } else {
            None
        }
    }
}
