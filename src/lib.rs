use lume_text_slide::{self as text_slide, Font, FontAssets, Lazy};
use text_slide::{Palette, TextAlign, TextBlock, Vertex, RuntimeOverlay, SlideSpec};

static FONT: Lazy<FontAssets> = Lazy::new(|| text_slide::make_font_assets(Font::Apricot_Mono));

pub use word_of_day_sidecar::WordPayload;

static SPEC_BYTES: Lazy<Vec<u8>> =
    Lazy::new(|| text_slide::serialize_spec(&word_of_day_slide_spec()));

pub fn word_of_day_slide_spec() -> SlideSpec<Vertex> {
    text_slide::default_panel_spec("word_of_day_scene", build_overlay(None), palette(), FONT.atlas.clone())
}

pub fn serialized_spec() -> &'static [u8] {
    &SPEC_BYTES
}

fn build_overlay(payload: Option<&WordPayload>) -> RuntimeOverlay<Vertex> {
    if let Some(payload) = payload {
        let part_line = if payload.part.is_empty() {
            "dictionary headline".to_string()
        } else {
            payload.part.to_uppercase()
        };
        let etymology_line = if payload.etymology.is_empty() {
            "No etymology available from the current source.".to_string()
        } else {
            payload.etymology.clone()
        };
        return text_slide::compose_overlay(&[
            title_block("WORD OF THE DAY"),
            TextBlock {
                text: &payload.word,
                x: 160.0,
                y: 54.0,
                scale: 1.32,
                color: [1.0, 0.92, 0.62, 1.0],
                align: TextAlign::Center,
                wrap_cols: Some(18),
            },
            TextBlock {
                text: &part_line,
                x: 160.0,
                y: 78.0,
                scale: 0.76,
                color: [0.72, 0.82, 0.92, 1.0],
                align: TextAlign::Center,
                wrap_cols: Some(20),
            },
            TextBlock {
                text: &payload.definition,
                x: 40.0,
                y: 104.0,
                scale: 0.88,
                color: [1.0, 1.0, 1.0, 1.0],
                align: TextAlign::Left,
                wrap_cols: Some(34),
            },
            TextBlock {
                text: &etymology_line,
                x: 40.0,
                y: 162.0,
                scale: 0.72,
                color: [0.78, 0.84, 0.90, 1.0],
                align: TextAlign::Left,
                wrap_cols: Some(36),
            },
            footer_block(&payload.updated),
        ], &FONT);
    }

    text_slide::compose_overlay(&[
        title_block("WORD OF THE DAY"),
        TextBlock {
            text: "Loading Merriam-Webster feed...",
            x: 160.0,
            y: 112.0,
            scale: 0.96,
            color: [1.0, 1.0, 1.0, 1.0],
            align: TextAlign::Center,
            wrap_cols: Some(24),
        },
    ], &FONT)
}

fn title_block(text: &'static str) -> TextBlock<'static> {
    TextBlock {
        text,
        x: 160.0,
        y: 26.0,
        scale: 1.05,
        color: [0.90, 0.76, 0.34, 1.0],
        align: TextAlign::Center,
        wrap_cols: None,
    }
}

fn footer_block<'a>(text: &'a str) -> TextBlock<'a> {
    TextBlock {
        text,
        x: 160.0,
        y: 198.0,
        scale: 0.78,
        color: [0.72, 0.82, 0.92, 1.0],
        align: TextAlign::Center,
        wrap_cols: None,
    }
}

fn palette() -> Palette {
    Palette {
        background: [0.08, 0.04, 0.02, 1.0],
        panel: [0.16, 0.09, 0.05, 0.96],
        accent: [0.44, 0.24, 0.10, 0.96],
        accent_soft: [0.26, 0.14, 0.08, 0.96],
    }
}

#[cfg(target_arch = "wasm32")]
lume_text_slide::VRX_64_slide::export_traced_entrypoints! {
    init = slide_init,
    update = slide_update,
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_spec_ptr() -> *const u8 {
    SPEC_BYTES.as_ptr()
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_spec_len() -> u32 {
    SPEC_BYTES.len() as u32
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_abi_version() -> u32 {
    lume_text_slide::VRX_64_slide::ABI_VERSION
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
fn slide_init() -> i32 {
    runtime_state::state().refresh();
    0
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
fn slide_update(_dt: f32) -> i32 {
    let mut state = runtime_state::state();
    if let Some(payload) = text_slide::channel_runtime::poll_json::<WordPayload>(&mut state.response_buf) {
        state.payload = Some(payload);
    }
    state.refresh();
    1
}

#[cfg(target_arch = "wasm32")]
mod runtime_state {
    use std::sync::{Mutex, MutexGuard, OnceLock};

    use super::{WordPayload, build_overlay};
    use text_slide::channel_runtime;
    use crate::text_slide;

    pub struct RuntimeState {
        pub payload: Option<WordPayload>,
        pub overlay_bytes: Vec<u8>,
        pub response_buf: Vec<u8>,
    }

    impl RuntimeState {
        fn new() -> Self {
            let mut state = Self {
                payload: None,
                overlay_bytes: Vec::new(),
                response_buf: vec![0u8; text_slide::channel_runtime::CHANNEL_BUF_BYTES],
            };
            state.refresh();
            state
        }

        pub fn refresh(&mut self) {
            self.overlay_bytes =
                text_slide::serialize_overlay(&build_overlay(self.payload.as_ref()));
        }
    }

    static STATE: OnceLock<Mutex<RuntimeState>> = OnceLock::new();

    pub fn state() -> MutexGuard<'static, RuntimeState> {
        STATE
            .get_or_init(|| Mutex::new(RuntimeState::new()))
            .lock()
            .unwrap()
    }
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_overlay_ptr() -> *const u8 {
    runtime_state::state().overlay_bytes.as_ptr()
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn vzglyd_overlay_len() -> u32 {
    runtime_state::state().overlay_bytes.len() as u32
}

#[cfg(test)]
mod tests {
    use word_of_day_sidecar::{parse_rss_item, parse_dictionary_payload};
    use super::*;

    #[test]
    fn spec_valid() {
        word_of_day_slide_spec().validate().unwrap();
    }

    #[test]
    fn rss_item_extracts_word_and_plain_description() {
        let body = r#"<?xml version="1.0"?>
            <rss><channel><item>
                <title>Word of the Day: serendipity</title>
                <description>&lt;b&gt;fortunate&lt;/b&gt; accident</description>
            </item></channel></rss>"#;
        let (word, desc) = parse_rss_item(body).expect("parse rss");
        assert_eq!(word, "serendipity");
        assert_eq!(desc, "fortunate accident");
    }

    #[test]
    fn dictionary_payload_uses_origin_and_truncates() {
        let body = r#"[
            {
                "origin": "From Greek ephemeros, lasting a day.",
                "meanings": [{
                    "partOfSpeech": "adjective",
                    "definitions": [{"definition": "Lasting for a very short time."}]
                }]
            }
        ]"#;
        let payload = parse_dictionary_payload("ephemeral", "fallback", body, 0)
            .expect("parse dictionary payload");
        assert_eq!(payload.part, "adjective");
        assert!(payload.definition.contains("short time"));
        assert!(payload.etymology.contains("Greek"));
    }
}
