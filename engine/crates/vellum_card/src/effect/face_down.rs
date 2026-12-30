//! Putting cards onto the battlefield face down by an effect: manifest, cloak, and "Put [cards]
//! onto the battlefield face down" with what they are there: "They're 5/5 artifact creatures",
//! "They're 2/2 Cyberman artifact creatures".

use super::{Choose, Effect, Objects, Players, Taken};
use crate::characteristics::Subtype;

/// "[Player] manifests [cards]" or "[player] cloaks [cards]" ([`Effect::Manifest`]): each card
/// becomes a 2/2 face-down creature and is put onto the battlefield under that player's
/// control, one at a time (CR 701.40e), or all together for a way that is no keyword action
/// ([`FaceDownWay::enter_together`]). Manifest: Mastery of the Unseen, Soul Summons,
/// Cloudform, Jeskai Infiltrator. Cloak: Ransom Note, Expose the Culprit, Hide in Plain Sight,
/// Cryptic Coat. Neither: Tezzeret, Cruel Machinist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// Who manifests, cloaks or puts the cards, and controls the face-down permanents.
    pub player: Players,
    /// The cards turned face down: the top of a library ([`Objects::LibraryTop`]) or cards in
    /// another zone.
    pub cards: Objects,
    /// Which face-down characteristics they get.
    pub way: FaceDownWay,
}

/// The way an effect puts a card onto the battlefield face down, which decides its
/// characteristics there: Soul Summons manifests, and Ransom Note and Hide in Plain Sight
/// cloak. Tezzeret, Cruel Machinist does neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FaceDownWay {
    /// Manifest (see CR 701.40a): a 2/2 with no text, [`crate::FaceIx::DOWN`], as on
    /// Whisperwood Elemental and Soul Summons.
    Manifest,
    /// Cloak (see CR 701.58a): a 2/2 with ward {2}, [`crate::FaceIx::DOWN_WARD`], as on
    /// Ransom Note and Cryptic Coat.
    Cloak,
    /// These cards enter together face down as colorless 5/5 artifact creatures with no name,
    /// text, subtypes or mana cost, [`crate::FaceIx::DOWN_ARTIFACT_5_5`], as on Tezzeret, Cruel
    /// Machinist (see CR 708.2). They are not manifested, so none can be turned face up for its
    /// mana cost.
    ArtifactCreature5_5,
    /// A nameless colorless 2/2 artifact creature of this subtype with no abilities, as on
    /// Cybership: "They're 2/2 Cyberman artifact creatures." The effect lists these
    /// characteristics (see CR 708.2a), so they are what a copy of the permanent copies. Cards put
    /// onto the battlefield this way enter together, and none is manifested, so none can be
    /// turned face up for its mana cost. The way is one that [`crate::FACE_DOWN_TYPED_WAYS`] lists.
    TypedArtifactCreature(Subtype),
    /// A nameless colorless 2/2 creature of this subtype with no abilities, which is no artifact,
    /// as on Illithid Harvester: "They're 2/2 Horror creatures." It is otherwise
    /// [`FaceDownWay::TypedArtifactCreature`]. The way is one that
    /// [`crate::FACE_DOWN_TYPED_WAYS`] lists.
    TypedCreature(Subtype),
    /// A nameless colorless creature with the size and abilities at this place of
    /// [`crate::FACE_DOWN_SPECS`], as Magar of the Magic Strings lists: "It's a 3/3 creature with
    /// ...". Not manifested, so it can't be turned face up for its mana cost.
    CreatureWithAbilities(crate::FaceDownSpecIx),
}

impl FaceDownWay {
    /// The face a card put onto the battlefield this way has.
    pub const fn face(self) -> crate::FaceIx {
        match self {
            FaceDownWay::Manifest => crate::FaceIx::DOWN,
            FaceDownWay::Cloak => crate::FaceIx::DOWN_WARD,
            FaceDownWay::ArtifactCreature5_5 => crate::FaceIx::DOWN_ARTIFACT_5_5,
            FaceDownWay::TypedArtifactCreature(subtype) => crate::FaceIx::down_artifact(subtype)
                .expect("a way that `FACE_DOWN_TYPED_WAYS` lists"),
            FaceDownWay::TypedCreature(subtype) => crate::FaceIx::down_creature(subtype)
                .expect("a way that `FACE_DOWN_TYPED_WAYS` lists"),
            FaceDownWay::CreatureWithAbilities(spec) => crate::FaceIx::down_spec(spec),
        }
    }

    /// What the definition check asks of it: a subtype needs a face of its own
    /// ([`crate::FACE_DOWN_TYPED_WAYS`]), without which [`FaceDownWay::face`] has none.
    pub(crate) const fn check(self) -> Result<(), crate::Malformed> {
        match self {
            FaceDownWay::TypedArtifactCreature(subtype)
                if crate::FaceIx::down_artifact(subtype).is_none() =>
            {
                Err(crate::Malformed::NotYet(
                    "a face-down artifact creature of a type that has no face-down face",
                ))
            }
            FaceDownWay::TypedCreature(subtype)
                if crate::FaceIx::down_creature(subtype).is_none() =>
            {
                Err(crate::Malformed::NotYet(
                    "a face-down creature of a type that has no face-down face",
                ))
            }
            FaceDownWay::Manifest
            | FaceDownWay::Cloak
            | FaceDownWay::ArtifactCreature5_5
            | FaceDownWay::TypedArtifactCreature(_)
            | FaceDownWay::TypedCreature(_)
            | FaceDownWay::CreatureWithAbilities(_) => Ok(()),
        }
    }

    /// Whether the cards enter at the same time and are only face down, where those that are
    /// manifested or cloaked enter one at a time and may be turned face up for their mana costs.
    pub const fn enter_together(self) -> bool {
        matches!(
            self,
            FaceDownWay::ArtifactCreature5_5
                | FaceDownWay::TypedArtifactCreature(_)
                | FaceDownWay::TypedCreature(_)
                | FaceDownWay::CreatureWithAbilities(_)
        )
    }

    /// Another way: manifest for cloak, and cloak for manifest.
    #[must_use]
    pub const fn other(self) -> FaceDownWay {
        match self {
            FaceDownWay::Manifest => FaceDownWay::Cloak,
            FaceDownWay::Cloak
            | FaceDownWay::ArtifactCreature5_5
            | FaceDownWay::TypedArtifactCreature(_)
            | FaceDownWay::TypedCreature(_)
            | FaceDownWay::CreatureWithAbilities(_) => FaceDownWay::Manifest,
        }
    }

    /// The verb as rules text says it, and its third-person form: ("manifest", "manifests")
    /// or ("cloak", "cloaks"), or for a way that is no keyword action ("put", "puts").
    pub const fn verbs(self) -> (&'static str, &'static str) {
        match self {
            FaceDownWay::Manifest => ("manifest", "manifests"),
            FaceDownWay::Cloak => ("cloak", "cloaks"),
            FaceDownWay::ArtifactCreature5_5
            | FaceDownWay::TypedArtifactCreature(_)
            | FaceDownWay::TypedCreature(_)
            | FaceDownWay::CreatureWithAbilities(_) => ("put", "puts"),
        }
    }
}

impl Effect {
    /// Whether this instruction, not one inside it, puts cards onto the battlefield face down in
    /// a way `asked` accepts: [`Effect::Manifest`], a pile cloaked
    /// ([`super::FaceDownEffect::CloakShuffled`], [`super::FaceDownEffect::ManifestShuffled`],
    /// [`super::FaceDownEffect::CloakShuffledTapped`]), or a look that puts the cards chosen onto the battlefield
    /// face down ([`crate::PutTo::BattlefieldFaceDown`]). So does one that turns permanents face
    /// down where they are ([`super::FaceDownEffect::TurnFaceDownAs`]) or returns them face down
    /// and tapped ([`super::FaceDownEffect::ReturnFaceDownTappedAs`]), or notes the name of the cards it puts
    /// ([`super::FaceDownEffect::PutFaceDownWithNotedName`]).
    pub fn turns_face_down(&self, asked: impl Fn(FaceDownWay) -> bool) -> bool {
        let puts = |choose: &Choose| choose.to.face_down().is_some_and(&asked);
        if let Effect::Manifest(manifest) = self {
            asked(manifest.way)
        } else if let Effect::Keyword(super::KeywordEffect::FaceDown(
            super::FaceDownEffect::TurnFaceDownAs(_, way)
            | super::FaceDownEffect::ReturnFaceDownTappedAs(_, _, way)
            | super::FaceDownEffect::PutFaceDownWithNotedName { way, .. },
        )) = self
        {
            asked(*way)
        } else if let Effect::Keyword(super::KeywordEffect::FaceDown(
            super::FaceDownEffect::CloakShuffled(_) | super::FaceDownEffect::CloakShuffledTapped(_),
        )) = self
        {
            asked(FaceDownWay::Cloak)
        } else if let Effect::Keyword(super::KeywordEffect::FaceDown(
            super::FaceDownEffect::ManifestShuffled(_),
        )) = self
        {
            asked(FaceDownWay::Manifest)
        } else if let Effect::Dig {
            take:
                Taken::Choose(choose)
                | Taken::ChooseAmount(choose, _)
                | Taken::ChooseLooked(choose)
                | Taken::ChooseRevealed(choose)
                | Taken::ChooseRevealedTotal { choice: choose, .. },
            ..
        } = self
        {
            puts(choose)
        } else if let Effect::Dig {
            take: Taken::ChooseThen(first, then) | Taken::ChooseThenRevealed(first, then),
            ..
        } = self
        {
            puts(first) || puts(then)
        } else {
            false
        }
    }

    /// "Manifest the top [count] cards of [players]'s library", as on Whisperwood Elemental
    /// and Soul Summons.
    pub const fn manifest_top(players: &'static Players, count: u8) -> Effect {
        Effect::face_down_top(players, count, FaceDownWay::Manifest)
    }

    /// "Cloak the top [count] cards of [players]'s library", as on Ransom Note and Cryptic Coat.
    pub const fn cloak_top(players: &'static Players, count: u8) -> Effect {
        Effect::face_down_top(players, count, FaceDownWay::Cloak)
    }

    /// "Manifest [cards]", cards in a zone other than the library, by the ability's
    /// controller, as on Jeskai Infiltrator and Ghastly Conscription.
    pub const fn manifest(cards: Objects) -> Effect {
        Effect::Manifest(Manifest {
            player: Players::You,
            cards,
            way: FaceDownWay::Manifest,
        })
    }

    /// "Cloak [cards]", cards in a zone other than the library, by the ability's controller,
    /// as on Expose the Culprit and Become Anonymous.
    pub const fn cloak(cards: Objects) -> Effect {
        Effect::Manifest(Manifest {
            player: Players::You,
            cards,
            way: FaceDownWay::Cloak,
        })
    }

    /// "Put [cards] onto the battlefield face down. They're 5/5 artifact creatures", cards in a
    /// zone other than the library, by the ability's controller, as on Tezzeret, Cruel Machinist.
    pub const fn put_face_down_as_artifacts(cards: Objects) -> Effect {
        Effect::Manifest(Manifest {
            player: Players::You,
            cards,
            way: FaceDownWay::ArtifactCreature5_5,
        })
    }

    /// "Put [cards] onto the battlefield face down under your control. They're 2/2 [subtype]
    /// artifact creatures", by the ability's controller, as on Cybership and The Cyber-Controller
    /// ([`FaceDownWay::TypedArtifactCreature`]).
    pub const fn put_face_down_as_typed_artifacts(cards: Objects, subtype: Subtype) -> Effect {
        Effect::Manifest(Manifest {
            player: Players::You,
            cards,
            way: FaceDownWay::TypedArtifactCreature(subtype),
        })
    }

    const fn face_down_top(players: &'static Players, count: u8, way: FaceDownWay) -> Effect {
        Effect::Manifest(Manifest {
            player: *players,
            cards: crate::effect::build::top_of_library(players, count),
            way,
        })
    }
}
