// Generated from the card store by `just card header`: notes go below the end marker.
//! Tazri, Stalwart Survivor {2}{W}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Each creature you control has "{T}: Add one mana of any of this creature's colors. Spend this
//! mana only to activate an ability of a creature. Activate only if this creature has another
//! activated ability."
//! {W}{U}{B}{R}{G}, {T}: Mill five cards. Put all creature cards with activated abilities that
//! aren't mana abilities from among the milled cards into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOf(&creature()),
    rider: None,
};

pub static CARD: CardDef = Printed::TazriStalwartSurvivor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of(mana("{W}{U}{B}{R}{G}"), &[CostPart::TAP])).effect(&sequence(
            &[
                mill(you(), 5),
                return_to_hand(Objects::Matching(
                    &Objects::Milled,
                    Filter::All(&[creature(), Filter::HasNonManaActivatedAbility]),
                )),
            ],
        )),
    ])
    .grants(&[Ability::mana_of(Cost::TAP, &[Term::colors_of_this()])
        .spent_only(&CREATURE_ABILITIES)
        .only_if(&Condition::HasAnotherActivatedAbility)])
    .card();
