// Generated from the card store by `just card header`: notes go below the end marker.
//! Estrid, the Masked {1}{G}{W}{U}
//! Legendary Planeswalker — Estrid, loyalty 3
//!
//! +2: Untap each enchanted permanent you control.
//! −1: Create a white Aura enchantment token named Mask attached to another target permanent. The
//! token has enchant permanent and umbra armor.
//! −7: Mill seven cards. Return all non-Aura enchantment cards from your graveyard to the
//! battlefield, then do the same for Aura cards.
//! Estrid, the Masked can be your commander.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

// Token printings as made by: Estrid, the Masked
static MASK: CardDef = Token::Mask
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::umbra_armor(),
    ])
    .card();

/// "Non-Aura enchantment cards."
const NON_AURA: Filter = Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    Filter::Not(&Filter::Subtype(Subtype::Aura)),
]);

pub static CARD: CardDef = Printed::EstridTheMasked
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&Effect::Untap(permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Enchanted { ours: false },
        ])))),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::permanent(Filter::Any).other())
            .effect(&Effect::Keyword(&KeywordEffect::CreateAttached {
                player: Players::You,
                token: &MASK,
                to: target(),
            })),
        Ability::activated(Cost::loyalty(-7)).effect(&sequence(&[
            mill(you(), 7),
            return_to_battlefield(cards_in(Zone::Graveyard, &you(), NON_AURA)),
            return_to_battlefield(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::Subtype(Subtype::Aura),
            )),
        ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(0).says_each()])
    .card()
    .creating(&[&MASK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ESTRID: &str = Card::EstridTheMasked;
    const COURSER: &str = Card::NyxbornCourser;
    const PACIFISM: &str = Card::Pacifism;
    const BOLT: &str = Card::LightningBolt;
    const PLAIN: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // Nothing but the returning Courser can take the Pacifism.
        Scenario::new("Estrid's Auras can enchant an enchantment returned before them")
            .interaction(&[COURSER, PACIFISM])
            .permanents(
                P0,
                &[Permanent::new(ESTRID).counters(CounterKind::Loyalty, 8)],
            )
            .graveyard(P0, &[PACIFISM, COURSER])
            .library(P0, &[Card::Island; 8])
            .actions(&[
                ME.activates(ESTRID, 2),
                Resolve,
                ME.controls(COURSER, 1),
                ME.controls(PACIFISM, 1),
            ]),
        Scenario::new("the Mask saves the permanent it is attached to")
            .interaction(&[BOLT])
            .battlefield(P0, &[ESTRID, PLAIN, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.activates(ESTRID, 1),
                ME.targets(PLAIN),
                Resolve,
                ME.controls(Token::Mask.name, 1),
                ME.casts(BOLT),
                ME.targets(PLAIN),
                Resolve,
                ME.controls(PLAIN, 1),
                ME.controls(Token::Mask.name, 0),
            ]),
    ];
}
