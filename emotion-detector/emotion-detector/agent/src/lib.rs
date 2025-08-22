use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn detect_emotion(text: &str) -> String {
    let text = text.to_lowercase();
    if text.contains("joy") || text.contains("excited") || text.contains("thrilled") {
        "joy".to_string()
    } else if text.contains("fear") || text.contains("scared") || text.contains("afraid") {
        "fear".to_string()
    } else if text.contains("anger") || text.contains("mad") || text.contains("furious") {
        "anger".to_string()
    } else {
        "neutral".to_string()
    }
}
