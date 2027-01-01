// Generated from the card store by `just card header`: notes go below the end marker.
//! Malevolent Hermit {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! {U}, Sacrifice this creature: Counter target noncreature spell unless its controller pays {3}.
//! Disturb {2}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Benevolent Geist
//! Creature — Spirit Wizard, 2/2
//!
//! Flying
//! Noncreature spells you control can't be countered.
//! If Benevolent Geist would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MalevolentHermit,
    PrintedShape::MalevolentHermit,
    &[
        Printed::MalevolentHermit
            .abilities(&[
                Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE]))
                    .target(&TargetSpec::one(
                        TargetKind::Spell,
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                    ))
                    .effect(&unless_its_controller_pays(&counter(target()), mana("{3}"))),
            ])
            .casting(&[CastingOption::Disturb(mana("{2}{U}"))]),
        Printed::BenevolentGeist
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::Counter(Objects::All {
                        zone: Zone::Stack,
                        filter: Filter::Not(&Filter::Types(Types::CREATURE)),
                    }),
                    when: When::Never,
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Benevolent Geist"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{2}{U}"))]),
    ],
);
