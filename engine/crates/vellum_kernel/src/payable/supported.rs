//! Which parts of a cost the casting and activation steps have code to pay.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use vellum_card::{Chosen, CostAction, CostPart, Measure, Removed, Zone};

use super::{activation, alternatives, cast_parts};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CostContext {
    Spell,
    Activation,
}

/// Which printed cost parts the shared casting and activation steps can pay. Mana
/// abilities paid by their own paths are checked separately.
pub(super) fn supports(part: &CostPart, context: CostContext) -> bool {
    match *part {
        part if activation::only_activations_pay(&part) => context == CostContext::Activation,
        part if cast_parts::only_spells_pay(&part) => context == CostContext::Spell,
        CostPart::Chosen(
            CostAction::Discard,
            Chosen { zone: Zone::Hand, measure: Measure::ExactlyX, other, .. },
        ) => context == CostContext::Activation || !other,
        CostPart::Life(_)
        // "Pay X life", with the X announced for the ability, or for the spell whose additional
        // cost it is (see CR 107.3a). No casting option asks for it ([`super::check`]).
        | CostPart::LifeX
        | CostPart::PayCounters(..)
        // One card in the payer's hand or permanent they control (see CR 701.4a).
        | CostPart::Behold(_)
        | CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                measure: Measure::Count(_),
                ..
            },
        )
        // A count of graveyard cards, or the X announced for the spell or ability, or collecting
        // evidence (see CR 701.59a).
        | CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                measure:
                    Measure::Count(_)
                    | Measure::ExactlyX
                    | Measure::TotalManaValue(_)
                    | Measure::ManaSymbols(..)
                    | Measure::CountOf(_),
                ..
            }
            // "Exile a creature you control": permanents, which go to exile together.
            // "Exile a nonland card from your hand".
            | Chosen { zone: Zone::Battlefield | Zone::Hand, measure: Measure::Count(_), .. },
        )
        // "Sacrifice a creature", or "Sacrifice X Squirrels", with the X announced for the ability
        // or for the spell whose additional cost it is (see CR 107.3a). [`super::check`] refuses a spell's
        // beside another part of its cost.
        | CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                // Or "any number of creatures", which may be none, or "all lands you control", which
                // leaves nothing to choose.
                measure: Measure::Count(_) | Measure::ExactlyX | Measure::AtLeast(0) | Measure::All,
                ..
            },
        )
        // Ninjutsu's "Return an unblocked attacking creature you control to its owner's hand"
        // is an activation's (see CR 702.49a), and beam me up's return a spell's.
        | CostPart::Chosen(
            CostAction::ReturnToHand | CostAction::BeamUp { .. },
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(_),
                ..
            },
        )
        // Blight (see CR 701.68a), and "put a +1/+1 counter on a creature you control": all
        // the counters on one chosen permanent.
        | CostPart::Chosen(
            CostAction::PutCounters(..),
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(1),
                ..
            },
        )
        // "Remove two +1/+1 counters from among artifacts you control" and "by removing six
        // counters from among creatures you control": one counter for each pick of a permanent
        // (see CR 118.3), or of a suspended card where the part's zone is exile.
        | CostPart::Chosen(
            CostAction::RemoveCounter(_),
            Chosen {
                zone: Zone::Battlefield | Zone::Exile,
                measure: Measure::Count(_) | Measure::ExactlyX,
                ..
            },
        )
        // "Put a card an opponent owns from exile into that player's graveyard".
        | CostPart::Chosen(
            CostAction::Process,
            Chosen {
                zone: Zone::Exile,
                measure: Measure::Count(1..),
                ..
            },
        )
        // "Exile the top creature card of your graveyard".
        | CostPart::ExileTopOfGraveyard { .. }
        // "Discard your hand", a spell's as [`super::cast_parts::whole_hand`] allows it.
        | CostPart::DiscardHand
        // "Exile a Fungus card from a graveyard" (any player's graveyard).
        | CostPart::Chosen(
            CostAction::ExileAny | CostAction::ExileFromOneGraveyard,
            Chosen {
                zone: Zone::Graveyard,
                measure: Measure::Count(1..),
                ..
            },
        )
        // Station's "Tap another untapped creature you control" and conspire's "tap two
        // untapped creatures you control" (see CR 702.78a) take a count. Crew's and a spell's
        // teamwork cost (see CR 702.194a) take a total power.
        | CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(_) | Measure::TotalPower(_),
                ..
            },
        ) => true,
        // An activation's {Q} (see CR 107.6), its mill (see CR 701.17b) and "Pay X {E}": a spell's
        // cost has none of them.
        // "Exert Basri" can always be paid (see CR 701.43b). "Reveal the creature type you chose"
        // is an activated ability's.
        // "Remove X charge counters from this artifact" and "−X" too, whose number the stack
        // entry keeps as its X.
        CostPart::This(
            CostAction::Untap
            | CostAction::Exert
            | CostAction::RevealChoice
            | CostAction::RevealChosenOpponent
            | CostAction::RemoveCounters(Some(_), Removed::X | Removed::AnyNumber | Removed::All),
        )
        | CostPart::LoyaltyX
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::PayCountersX(_)
        | CostPart::RevealHand
        // "Put a card from your hand on top of your library" as an activation cost.
        | CostPart::Chosen(
            CostAction::PutOnTop,
            Chosen {
                zone: Zone::Hand,
                measure: Measure::Count(1),
                ..
            },
        )
        // "Remove X counters from an artifact or creature you control", from one permanent.
        | CostPart::Chosen(
            CostAction::RemoveCountersFromOne,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::ExactlyX,
                ..
            },
        )
        // "Exile one or more creature cards from your graveyard", as many as the player likes.
        | CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                measure: Measure::AtLeast(1..),
                ..
            }
            // "Exile one or more other artifacts you control with total mana value X".
            | Chosen {
                zone: Zone::Battlefield,
                measure: Measure::TotalManaValueX,
                ..
            }
            // "Exile an instant or sorcery spell you control".
            | Chosen {
                zone: Zone::Stack,
                measure: Measure::Count(1),
                ..
            },
        )
        // "Discard two nonland cards with the same name".
        | CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                // Or "three cards with different names".
                measure: Measure::SameName(2) | Measure::DifferentNames(2..),
                ..
            },
        )
        // "Reveal two cards from your hand that share a color".
        | CostPart::Chosen(
            CostAction::Reveal,
            Chosen {
                zone: Zone::Hand,
                measure: Measure::SharedColor(2..),
                ..
            },
        )
        // "Put three cards from your graveyard on the bottom of your library".
        | CostPart::Chosen(
            CostAction::Bottom,
            Chosen {
                zone: Zone::Graveyard,
                measure: Measure::Count(1..),
                ..
            },
        )
        // "A card you exiled with cards named Caller of the Untamed", chosen as X is announced.
        | CostPart::Chosen(
            CostAction::Choose,
            Chosen {
                zone: Zone::Exile,
                measure: Measure::Count(1),
                ..
            },
        )
        // "Untap two tapped creatures you control" (see CR 701.26b).
        | CostPart::Chosen(
            CostAction::Untap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(1..),
                ..
            },
        )
        // "Sacrifice one or more artifacts", as many as the player likes.
        | CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                // Or "three artifact tokens with different names", or "a Swamp and a Forest", or
                // "up to three permanents", which may be none.
                measure:
                    Measure::AtLeast(1..)
                    | Measure::DifferentNames(2..)
                    | Measure::EachOf(_)
                    | Measure::UpTo(_),
                ..
            },
        ) => context == CostContext::Activation,
        CostPart::This(
            CostAction::Tap
            | CostAction::Sacrifice
            | CostAction::Discard
            | CostAction::Reveal
            | CostAction::RemoveCounter(_)
            | CostAction::RemoveCounters(_, Removed::Exactly(_)),
        )
        | CostPart::Loyalty(_)
        // Craft's materials (see CR 702.167a), as many as it says, "one or more", or one of
        // each kind it names, or two or more that share a card type.
        | CostPart::Materials(Chosen {
            measure: Measure::Count(_)
                | Measure::AtLeast(1..)
                | Measure::EachOf(_)
                | Measure::SharedCardType(2..),
            ..
        })
        | CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::ForGeneric(_) | Measure::ForGenericX | Measure::ForMana | Measure::ExactlyX,
                ..
            },
        )
        // The total cost: its own mana, generic mana for an amount and any restriction on X.
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        // "Sacrifice Deconstruction Hammer", "Remove all aim counters from Hankyu": the granter.
        | CostPart::Granter(
            CostAction::Exile
            | CostAction::Tap
            | CostAction::Sacrifice
            | CostAction::Unattach
            | CostAction::RemoveCounters(Some(_), Removed::All),
        )
        | CostPart::UnattachFromSource(_) => context != CostContext::Spell,
        // "Choose a creature you control or a warped creature card you own in exile".
        CostPart::Choose(_)
        // "Behold an Elf and exile it", which nothing but an additional cost of a spell says.
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. }
        // Splice costs alone ask for it (see CR 702.47a).
        | CostPart::OpponentGainsLife(_)
        | CostPart::EachOtherPlayerGainsLife(_)
        | CostPart::TargetOpponentDraws(_)
        // "Discard X cards at random" is only a spell's additional cost (see CR 107.3a), and so is
        // "blight X", which puts X counters on one creature (see CR 701.68a).
        | CostPart::DiscardAtRandomX
        // Sticker kicker's "as an additional cost to cast this spell, if it's kicked" (see CR 702.33h).
        | CostPart::StickerKicker
        | CostPart::Chosen(
            CostAction::PutXCounters(_),
            Chosen { zone: Zone::Battlefield, measure: Measure::Count(1), .. },
        )
        | CostPart::ManaForOthersInGraveyard(_)
        // Harmonize's "tapping up to one untapped creature you control", which its own
        // casting step chooses and taps, and "tap any number of untapped creatures you control",
        // which may be none.
        | CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::UpTo(1) | Measure::AtLeast(0),
                ..
            },
        )
        | CostPart::Chosen(
            CostAction::Exile,
            // Nethergoyf's escape: "Exile any number of other cards from your graveyard with
            // four or more card types among them".
            Chosen {
                zone: Zone::Graveyard,
                // Or evidence of the total mana value of the permanents the spell targets.
                measure: Measure::CardTypes(_) | Measure::TargetsManaValue,
                ..
            },
        )
        // "Sacrifice half the lands you control, rounded up".
        | CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::HalfUp,
                ..
            },
        )
        // "As an additional cost to cast this spell, reveal a colorless creature card from your
        // hand" (see CR 701.20a).
        | CostPart::Chosen(
            CostAction::Reveal,
            Chosen {
                zone: Zone::Hand,
                measure: Measure::Count(1),
                ..
            },
        ) => context == CostContext::Spell,
        // A spell's "waterbend {N}" or "waterbend {X}" as an additional cost, which the
        // casting steps pay as they pay a waterbend cost's taps for an activation.
        CostPart::OneOf(_) if context == CostContext::Spell && part.spell_waterbend().is_some() => {
            true
        }
        CostPart::OneOf(costs) => alternatives::one_of_supported(costs, context),
        // "Discard a card at random" as an activation cost or a spell's additional cost (see
        // CR 601.2h): paid last.
        CostPart::DiscardAtRandom(n) => n > 0,
        // "Roll a d8", an activation cost paid last too ([`activation::check`] says which
        // abilities may have one).
        CostPart::RollDie(sides) => sides > 1 && context == CostContext::Activation,
        // Only an effect asks for an amount that it works out.
        CostPart::This(_)
        | CostPart::Chosen(..)
        | CostPart::LifeFor(_)
        | CostPart::GenericFor(_)
        | CostPart::ManaForEach(..)
        | CostPart::PayCountersFor(..)
        | CostPart::GetPoison(_)
        | CostPart::Materials(_)
        | CostPart::Granter(_) => false,
    }
}
