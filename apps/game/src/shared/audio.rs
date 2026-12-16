//! Browser audio bridge to the WebAudio shell in `web/index.html`.
//!
//! ponytail: native builds are silent; browser is the primary target and Bevy audio
//! pulls ALSA on Linux. Add a native audio backend when native sound is required.

pub fn play_sfx(cue: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let global = js_sys::global();
        let Ok(audio) = js_sys::Reflect::get(&global, &"blockfolkAudio".into()) else {
            return;
        };
        let Ok(func) = js_sys::Reflect::get(&audio, &"sfx".into()) else {
            return;
        };
        if let Ok(func) = func.dyn_into::<js_sys::Function>() {
            let _ = func.call1(&audio, &cue.into());
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = cue;
    }
}
