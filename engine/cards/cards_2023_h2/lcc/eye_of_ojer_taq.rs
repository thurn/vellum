// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Ojer Taq {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! Craft with two that share a card type {6} ({6}, Exile this artifact, Exile the two from among
//! other permanents you control and/or cards from your graveyard: Return this card transformed
//! under its owner's control. Craft only as a sorcery.)
//!
//! Apex Observatory
//! Artifact
//!
//! This artifact enters tapped. As it enters, choose a card type shared among two exiled cards used
//! to craft it.
//! {T}: The next spell you cast this turn of the chosen type can be cast without paying its mana
//! cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NEXT_OF_CHOSEN_TYPE_FREE: RuleChange =
    RuleChange::cast_without_paying(Players::You, Filter::Chosen(ChosenKind::CardType), None);

pub static CARD: CardDef = card_with_shape(
    Card::EyeOfOjerTaq,
    PrintedShape::EyeOfOjerTaq,
    &[
        Printed::EyeOfOjerTaq.abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(1)),
            Ability::craft(Cost::of(
                mana("{6}"),
                &CostPart::craft(Chosen::sharing_card_type(2)),
            )),
        ]),
        Printed::ApexObservatory.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::replacing(&Replacement::choose_shared_card_type_as_enters(2))
                .in_paragraph_before(),
            Ability::activated(Cost::TAP).effect(&Effect::Keyword(&KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellFree(you(), &NEXT_OF_CHOSEN_TYPE_FREE),
            ))),
        ]),
    ],
);
