// Generated from the card store by `just card header`: notes go below the end marker.
//! Dennick, Pious Apprentice {W}{U}
//! Legendary Creature — Human Soldier, 2/3
//!
//! Lifelink
//! Cards in graveyards can't be the targets of spells or abilities.
//! Disturb {2}{W}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Dennick, Pious Apparition
//! Legendary Creature — Spirit Soldier, 3/2
//!
//! Flying
//! Whenever one or more creature cards are put into graveyards from anywhere, investigate. This
//! ability triggers only once each turn. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! If Dennick would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

/// "Cards in graveyards can't be the targets of spells or abilities."
static NO_GRAVEYARD_TARGETS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::TargetGraveyardCards,
    when: When::Never,
};

/// "Whenever one or more creature cards are put into graveyards from anywhere".
const CREATURE_CARDS_PUT_INTO_GRAVEYARDS: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard { from: None },
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
)
.whose(Players::EachPlayer)
.batched();

pub static CARD: CardDef = card_with_shape(
    Card::DennickPiousApprentice,
    PrintedShape::DennickPiousApprentice,
    &[
        Printed::DennickPiousApprentice
            .keywords(Keywords::LIFELINK)
            .casting(&[CastingOption::Disturb(mana("{2}{W}{U}"))])
            .abilities(&[Ability::rule_change(&NO_GRAVEYARD_TARGETS)]),
        Printed::DennickPiousApparition
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&CREATURE_CARDS_PUT_INTO_GRAVEYARDS)
                    .triggers_once_each_turn()
                    .effect(&investigate()),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Dennick, Pious Apparition"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{2}{W}{U}"))]),
    ],
)
.creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DENNICK: &str = Card::DennickPiousApprentice;
    const DISENTOMB: &str = Card::Disentomb;
    const LAND: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // Disentomb has no other target. The land in hand gives its player something to decide.
        Scenario::new("Dennick keeps cards in every graveyard from being targeted")
            .interaction(&[DISENTOMB])
            .battlefield(P0, &[DENNICK, LAND])
            .hand(P0, &[DISENTOMB, LAND])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: DISENTOMB,
                available: false,
            })]),
        Scenario::new("Dennick, Pious Apparition lets cards in graveyards be targeted")
            .interaction(&[DISENTOMB])
            .permanents(
                P0,
                &[Permanent::new(DENNICK).transformed(), Permanent::new(LAND)],
            )
            .hand(P0, &[DISENTOMB])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(DISENTOMB),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        // Two creature cards at different times in one turn, one of them an opponent's.
        Scenario::new("Dennick, Pious Apparition investigates once in a turn")
            .interaction(&[Card::Murder])
            .permanents(
                P0,
                &[
                    Permanent::new(DENNICK).transformed(),
                    Permanent::new(Prop::Vanilla),
                    Permanent::new(LAND),
                    Permanent::new(LAND),
                    Permanent::new(LAND),
                    Permanent::new(LAND),
                    Permanent::new(LAND),
                    Permanent::new(LAND),
                ],
            )
            .hand(P0, &[Card::Murder, Card::Murder])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Prop::Flier),
                Resolve,
                stack(1),
                Resolve,
                ME.controls("Clue Token", 1),
                ME.casts(Card::Murder),
                ME.targets(Prop::Vanilla),
                Resolve,
                stack(0),
                ME.controls("Clue Token", 1),
            ]),
    ];
}
