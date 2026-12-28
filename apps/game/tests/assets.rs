use std::path::Path;

#[test]
fn required_assets_exist() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let mut files: Vec<String> = [
        "audio/shared/background.wav",
        "audio/shared/ui_confirm.wav",
        "audio/shared/ui_type.wav",
        "audio/features/world/break.wav",
        "audio/features/world/hit_dirt.wav",
        "audio/features/world/break_dirt.wav",
        "audio/features/world/hit_rock.wav",
        "audio/features/world/break_rock.wav",
        "audio/features/world/hit_lava.wav",
        "audio/features/world/break_lava.wav",
        "audio/features/world/hit_crop.wav",
        "audio/features/world/break_crop.wav",
        "audio/features/world/place.wav",
        "audio/features/player/jump.wav",
        "textures/features/inventory/dirt_seed.png",
        "textures/features/inventory/hand.png",
        "textures/features/world/boundary.png",
        "textures/features/world/door.png",
        "textures/features/world/bedrock.png",
        "textures/features/world/sky.png",
        "textures/features/player/player_shadow.png",
        "textures/shared/ui_backdrop.png",
        "textures/shared/ui_button_green.png",
        "textures/shared/ui_button_blue.png",
        "textures/shared/ui_button_gold.png",
        "textures/shared/ui_panel_wood.png",
        "textures/shared/ui_input_dark.png",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    files.push("textures/features/world/dirt_atlas.png".to_string());
    files.push("textures/features/world/rock_atlas.png".to_string());
    files.push("textures/features/world/lava_atlas.png".to_string());
    files.push("textures/features/world/crops_atlas.png".to_string());
    files.push("textures/features/world/dirt_mask_0.png".to_string());
    files.push("textures/features/world/rock_0.png".to_string());
    files.push("textures/features/world/lava_0.png".to_string());
    files.extend((1..=3).map(|i| format!("textures/features/world/crack_{i}.png")));
    files.push("textures/features/player/player_atlas.png".to_string());
    for file in files {
        assert!(root.join(&file).is_file(), "missing asset: {file}");
    }
}
