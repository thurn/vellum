// Generated from the card store by `just card header`: notes go below the end marker.
//! The Enigma Jewel {U}
//! Legendary Artifact
//!
//! The Enigma Jewel enters tapped.
//! {T}: Add {C}{C}. Spend this mana only to activate abilities.
//! Craft with four or more nonlands with activated abilities {8}{U} ({8}{U}, Exile this artifact,
//! Exile the four or more from among other permanents you control and/or cards in your graveyard:
//! Return this card transformed under its owner's control. Craft only as a sorcery.)
//!
//! Locus of Enlightenment
//! Legendary Artifact
//!
//! Locus of Enlightenment has each activated ability of the exiled cards used to craft it. You may
//! activate each of those abilities only once each turn.
//! Whenever you activate an ability that isn't a mana ability, copy it. You may choose new targets
//! for the copy.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to activate abilities."
static ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Any),
    rider: None,
};

static LENT: Lent = Lent {
    from: LentFrom::ExiledWithThis(Filter::Any),
    which: Lends::ActivatedOnceEachTurn,
};

static HAS_THEIR_ABILITIES: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[Modification::Lend(&LENT)],
};

pub static CARD: CardDef = card_with_shape(
    Card::TheEnigmaJewel,
    PrintedShape::TheEnigmaJewel,
    &[
        Printed::TheEnigmaJewel.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&ABILITIES),
            Ability::craft(Cost::of(
                mana("{8}{U}"),
                &CostPart::craft(Chosen::materials(
                    Filter::All(&[nonland(), Filter::HasActivatedAbility]),
                    Measure::AtLeast(4),
                )),
            )),
        ]),
        Printed::LocusOfEnlightenment.abilities(&[
            Ability::static_ability(&HAS_THEIR_ABILITIES),
            Ability::triggered(&Trigger::activates(you()))
                .effect(&copy_spell(Objects::TriggeredOn)),
        ]),
    ],
);
