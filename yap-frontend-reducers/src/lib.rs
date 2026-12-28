//! Pure challenge state machines and computed views, with data-only host effects.
//! Keep dependencies lean and never depend on yap-frontend-rs:
//! this crate must also support a small standalone WASM for the MCP widget.
#[macro_use]
pub mod palette;
pub mod book_sentence;
pub use book_sentence::*;
pub mod deck_load;
pub use deck_load::*;

pub mod definition;
pub use definition::*;
pub mod background;
pub use background::*;
pub mod design;
pub use design::*;
pub mod pending;
pub use pending::*;
pub mod proper_nouns;
pub use proper_nouns::*;
pub mod story;
pub use story::*;
pub mod sync_status;
pub use sync_status::*;
pub mod transcription;
pub use transcription::*;

#[bridgerton::bridge(transparent)]
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub enum Sound {
    AiDoneGrading,
    Success,
}

/// How a graded sentence went, which picks the headline and its tint.
#[bridgerton::bridge(transparent)]
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum VerdictTone {
    Perfect,
    /// Right apart from spelling slips.
    Almost,
    Wrong,
}

#[bridgerton::bridge(transparent)]
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct VerdictHeadline {
    pub tone: VerdictTone,
    pub text: String,
}

impl From<VerdictTone> for VerdictHeadline {
    fn from(tone: VerdictTone) -> Self {
        let text = match tone {
            VerdictTone::Perfect => yap_i18n::tr!("verdict-nailed-it"),
            VerdictTone::Almost => yap_i18n::tr!("verdict-almost"),
            VerdictTone::Wrong => yap_i18n::tr!("verdict-not-quite"),
        };
        VerdictHeadline { tone, text }
    }
}

pub mod translation;
pub use translation::*;

use language_utils::{TtsProvider, TtsRequest};
#[bridgerton::bridge(transparent)]
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
pub struct AudioRequest {
    pub request: TtsRequest,
    pub provider: TtsProvider,
}
