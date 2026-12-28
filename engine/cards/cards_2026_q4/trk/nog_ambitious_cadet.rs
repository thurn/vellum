// Generated from the card store by `just card header`: notes go below the end marker.
//! Nog, Ambitious Cadet {B}{G}
//! Legendary Creature — Ferengi Rogue, 2/2
//!
//! Menace
//! {1}: If Nog is a Rogue, he becomes a Ferengi Scout with base power and toughness 3/4 and gains
//! "Whenever Nog becomes tapped, surveil 2."
//! {3}: If Nog is a Scout, he becomes a Ferengi Officer and gains "You may play lands from your
//! graveyard" and "You may play an additional land on each of your turns."
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NogAmbitiousCadet
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Rogue)),
            &modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Ferengi),
                    Modification::AddSubtype(Subtype::Scout),
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(4)),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            ),
        )),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Scout)),
            &modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Ferengi),
                    Modification::AddSubtype(Subtype::Officer),
                    Modification::grant(1),
                    Modification::grant(2),
                ],
                Duration::Indefinite,
            ),
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::Name)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .grants(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&surveil(you(), 2)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::NogAmbitiousCadet;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "as an Officer, Nog lets his controller play two lands, one from the graveyard",
        )
        .battlefield(
            P0,
            &[SELF, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
        )
        .hand(P0, &[Card::Forest])
        .graveyard(P0, &[Card::Island])
        .actions(&[
            ME.activates(SELF, 0),
            Resolve,
            ME.pt(SELF, 3, 4),
            ME.has_subtype(SELF, Subtype::Scout, true),
            ME.has_subtype(SELF, Subtype::Rogue, false),
            ME.activates(SELF, 1),
            Resolve,
            ME.pt(SELF, 3, 4),
            ME.has_subtype(SELF, Subtype::Officer, true),
            ME.has_subtype(SELF, Subtype::Scout, false),
            ME.plays(Card::Forest),
            ME.plays(Card::Island),
            ME.controls(Card::Forest, 1),
            ME.controls(Card::Island, 1),
        ]),
        Scenario::new("while he is a Rogue, Nog's last ability does nothing")
            .battlefield(P0, &[SELF, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::Forest])
            .graveyard(P0, &[Card::Island])
            .actions(&[
                ME.activates(SELF, 1),
                Resolve,
                ME.pt(SELF, 2, 2),
                ME.has_subtype(SELF, Subtype::Rogue, true),
                ME.has_subtype(SELF, Subtype::Officer, false),
                ME.plays(Card::Forest),
                ME.has(Zone::Graveyard, Card::Island, 1),
            ]),
    ];
}
