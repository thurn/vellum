//! Putting cards onto the battlefield face down by an effect: manifest, cloak, and "Put [cards]
//! onto the battlefield face down. They're 5/5 artifact creatures."

use super::{Choose, Effect, Objects, Players, Taken};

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
}

impl FaceDownWay {
    /// The face a card put onto the battlefield this way has.
    pub const fn face(self) -> crate::FaceIx {
        match self {
            FaceDownWay::Manifest => crate::FaceIx::DOWN,
            FaceDownWay::Cloak => crate::FaceIx::DOWN_WARD,
            FaceDownWay::ArtifactCreature5_5 => crate::FaceIx::DOWN_ARTIFACT_5_5,
        }
    }

    /// Whether the cards enter at the same time and are only face down, where those that are
    /// manifested or cloaked enter one at a time and may be turned face up for their mana costs.
    pub const fn enter_together(self) -> bool {
        matches!(self, FaceDownWay::ArtifactCreature5_5)
    }

    /// Another way: manifest for cloak, and cloak for manifest.
    #[must_use]
    pub const fn other(self) -> FaceDownWay {
        match self {
            FaceDownWay::Manifest => FaceDownWay::Cloak,
            FaceDownWay::Cloak | FaceDownWay::ArtifactCreature5_5 => FaceDownWay::Manifest,
        }
    }

    /// The verb as rules text says it, and its third-person form: ("manifest", "manifests")
    /// or ("cloak", "cloaks"), or for a way that is no keyword action ("put", "puts").
    pub const fn verbs(self) -> (&'static str, &'static str) {
        match self {
            FaceDownWay::Manifest => ("manifest", "manifests"),
            FaceDownWay::Cloak => ("cloak", "cloaks"),
            FaceDownWay::ArtifactCreature5_5 => ("put", "puts"),
        }
    }
}

impl Effect {
    /// Whether this instruction, not one inside it, puts cards onto the battlefield face down in
    /// a way `asked` accepts: [`Effect::Manifest`], a pile cloaked
    /// ([`super::KeywordEffect::CloakShuffled`], [`super::KeywordEffect::ManifestShuffled`],
    /// [`super::KeywordEffect::CloakShuffledTapped`]), or a look that puts the cards chosen onto the battlefield
    /// face down ([`crate::PutTo::BattlefieldFaceDown`]).
    pub fn turns_face_down(&self, asked: impl Fn(FaceDownWay) -> bool) -> bool {
        let puts = |choose: &Choose| choose.to.face_down().is_some_and(&asked);
        if let Effect::Manifest(manifest) = self {
            asked(manifest.way)
        } else if let Effect::Keyword(
            super::KeywordEffect::CloakShuffled(_) | super::KeywordEffect::CloakShuffledTapped(_),
        ) = self
        {
            asked(FaceDownWay::Cloak)
        } else if let Effect::Keyword(super::KeywordEffect::ManifestShuffled(_)) = self {
            asked(FaceDownWay::Manifest)
        } else if let Effect::Dig {
            take:
                Taken::Choose(choose)
                | Taken::ChooseAmount(choose, _)
                | Taken::ChooseLooked(choose)
                | Taken::ChooseRevealed(choose),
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

    const fn face_down_top(players: &'static Players, count: u8, way: FaceDownWay) -> Effect {
        Effect::Manifest(Manifest {
            player: *players,
            cards: crate::effect::build::top_of_library(players, count),
            way,
        })
    }
}
