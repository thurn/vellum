//! What a permanent does as it is turned face up ([`Replaced::ThisTurnedFaceUp`]).

use super::{Replaced, Replacement, Rewrite};
use crate::Amount;
use crate::continuous::Duration;
use crate::counter::CounterKind;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::ExceptIx;

impl Replacement {
    /// "As this creature is turned face up, it becomes your choice of [forms]" ([CR 708.11],
    /// [CR 707.2]): the controller chooses one of `forms` while the permanent is being turned face
    /// up, before state-based actions are checked and before anything triggers. The chosen form is
    /// part of its copiable values.
    ///
    /// "As this creature enters or is turned face up, it becomes your choice of 5/1 or 1/5"
    /// (Aquamorph Entity) is [`Replacement::enters_as_form`] and then this one, with the same
    /// forms, [`crate::Ability::in_paragraph_before`].
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    /// [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811
    pub const fn turned_face_up_as_form(forms: &'static [ExceptIx]) -> Replacement {
        Replacement {
            replaces: Replaced::ThisTurnedFaceUp,
            rewrite: Rewrite::EntersAsForm(forms),
        }
    }

    /// "As this creature is turned face up, put N [kind] counters on it." ([CR 708.11]): "If a
    /// face-down permanent would have an 'As [this permanent] is turned face up . . .' ability
    /// after it's turned face up, that ability is applied while that permanent is being turned
    /// face up, not afterward." So the counters are there before anything triggers, and nobody
    /// can respond. The amount is a number, or an [`Amount::Count`] of permanents on the
    /// battlefield, which counts them at that moment: the card table refuses any other. Bubble
    /// Smuggler has it.
    ///
    /// "As this creature enters or is turned face up, put X +1/+1 counters on it" (Crowd-Control
    /// Warden) is [`Replacement::enters_with_counters`] and then this one, with the same kind and
    /// amount, [`crate::Ability::in_paragraph_before`].
    ///
    /// [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811
    pub const fn turned_face_up_with_counters(
        kind: CounterKind,
        n: &'static Amount,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::ThisTurnedFaceUp,
            rewrite: Rewrite::EntersWithCounters(kind, n),
        }
    }

    /// "As this Aura is turned face up, you may attach it to a [permanent `among` accepts]"
    /// ([CR 708.11], see [CR 701.3a]). Its controller chooses a permanent that it could enchant while
    /// it is being turned face up, before state-based actions are checked and before anything triggers.
    /// The choice is no target, so hexproof and shroud do not matter, but protection does. An Aura
    /// that they don't attach is put into its owner's graveyard (see [CR 704.5m]). Gift of Doom.
    ///
    /// [CR 701.3a]: https://yawgatog.com/resources/magic-rules/#R7013a
    /// [CR 704.5m]: https://yawgatog.com/resources/magic-rules/#R7045m
    /// [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811
    pub const fn turned_face_up_attached(among: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::ThisTurnedFaceUp,
            rewrite: Rewrite::MayAttachTo(among),
        }
    }

    /// "As this creature is turned face up, you may choose another creature on the battlefield.
    /// If you do, until this creature is turned face down, it becomes a copy of that creature,
    /// except [the exception at `except`]." It becomes the copy while it is being turned face up
    /// ([CR 708.11]), so it is the copy's "as this is turned face up" abilities that then apply.
    /// The creature is chosen, not targeted, and never the permanent itself.
    ///
    /// "As this creature enters or is turned face up, ..." (Vesuvan Shapeshifter) is
    /// [`Replacement::become_copy_as_enters`] for [`Duration::UntilTurnedFaceDown`] and then
    /// this one, with the same filter and exception, [`crate::Ability::in_paragraph_before`].
    ///
    /// [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811
    pub const fn turned_face_up_as_copy(
        of: &'static Filter,
        except: Option<ExceptIx>,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::ThisTurnedFaceUp,
            rewrite: Rewrite::EnterAsCopy {
                of,
                zone: Zone::Battlefield,
                tapped: false,
                except,
                when_you_do: None,
                duration: Duration::UntilTurnedFaceDown,
                type_counters: &[],
            },
        }
    }
}
