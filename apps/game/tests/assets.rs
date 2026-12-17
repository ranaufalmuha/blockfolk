use std::path::Path;

#[test]
fn required_assets_exist() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut files = vec![
        "audio/shared/background.wav",
        "audio/shared/ui_confirm.wav",
        "audio/shared/ui_type.wav",
        "audio/features/world/break.wav",
        "audio/features/world/place.wav",
        "audio/features/player/jump.wav",
        "textures/features/inventory/dirt_seed.png",
        "textures/shared/ui_backdrop.png",
        "textures/shared/ui_button_green.png",
        "textures/shared/ui_button_blue.png",
        "textures/shared/ui_button_gold.png",
        "textures/shared/ui_panel_wood.png",
        "textures/shared/ui_input_dark.png",
    ];
    let dynamic: Vec<String> = (0..16)
        .map(|i| format!("textures/features/world/dirt_mask_{i}.png"))
        .chain((0..2).map(|i| format!("textures/features/world/rock_{i}.png")))
        .chain((0..4).map(|i| format!("textures/features/world/lava_{i}.png")))
        .chain((1..=3).map(|i| format!("textures/features/world/crack_{i}.png")))
        .collect();
    files.extend(dynamic.iter().map(String::as_str));
    for file in files {
        assert!(root.join(file).is_file(), "missing asset: {file}");
    }
}
