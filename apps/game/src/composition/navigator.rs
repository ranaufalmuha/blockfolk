use bevy::ecs::observer::On;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui_widgets::{Activate, Button};
use game_core::{MAX_WORLD_NAME_LEN, PlayerState, WorldName};

use crate::features::inventory::InventoryState;
use crate::features::player::PlayerView;
use crate::features::world::WorldState;
use crate::shared::audio::play_sfx;

pub const PREVIEW_GENERATION: u64 = 1;

const UI_BACKDROP: &str = "textures/shared/ui_backdrop.png";
const UI_BUTTON_GREEN: &str = "textures/shared/ui_button_green.png";
const UI_BUTTON_BLUE: &str = "textures/shared/ui_button_blue.png";
const UI_BUTTON_GOLD: &str = "textures/shared/ui_button_gold.png";
const UI_PANEL_WOOD: &str = "textures/shared/ui_panel_wood.png";
const UI_INPUT_DARK: &str = "textures/shared/ui_input_dark.png";

const ACCENT: Color = Color::srgb(1.0, 0.87, 0.38);
const TEXT_MAIN: Color = Color::srgb(1.0, 0.97, 0.86);
const TEXT_MUTED: Color = Color::srgb(0.96, 0.86, 0.66);
const TEXT_DARK: Color = Color::srgb(0.17, 0.09, 0.04);
const SHADOW: Color = Color::srgba(0.06, 0.04, 0.02, 0.7);

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    SearchWorld,
    InWorld,
}

#[derive(Resource)]
pub struct PreviewWorldName(pub String);

impl Default for PreviewWorldName {
    fn default() -> Self {
        Self("BLOCKFOLK".into())
    }
}

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
enum MenuPanel {
    #[default]
    None,
    Options,
    About,
}

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct SearchRoot;

#[derive(Component)]
struct MenuText;

#[derive(Component)]
struct InfoPanel;

#[derive(Component)]
struct PanelTitle;

#[derive(Component)]
struct PanelBody;

#[derive(Component, Clone, Copy)]
enum MenuButton {
    PlayOnline,
    Options,
    About,
    Login,
    Enter,
    Back,
    ClosePanel,
}

#[derive(Clone, Copy)]
enum ButtonKind {
    Green,
    Blue,
    Gold,
}

impl ButtonKind {
    fn texture(self) -> &'static str {
        match self {
            ButtonKind::Green => UI_BUTTON_GREEN,
            ButtonKind::Blue => UI_BUTTON_BLUE,
            ButtonKind::Gold => UI_BUTTON_GOLD,
        }
    }
}

#[derive(Component)]
struct OfflineHud;

pub struct NavigatorPlugin;

impl Plugin for NavigatorPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<PreviewWorldName>()
            .init_resource::<MenuPanel>()
            .add_observer(on_menu_button)
            .add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(OnExit(AppState::Menu), despawn_menu)
            .add_systems(OnEnter(AppState::SearchWorld), spawn_search)
            .add_systems(OnExit(AppState::SearchWorld), despawn_search)
            .add_systems(OnEnter(AppState::InWorld), enter_world)
            .add_systems(OnExit(AppState::InWorld), leave_world)
            .add_systems(
                Update,
                (menu_input, sync_info_panel).run_if(in_state(AppState::Menu)),
            )
            .add_systems(
                Update,
                (search_input, update_search_text).run_if(in_state(AppState::SearchWorld)),
            )
            .add_systems(Update, world_controls.run_if(in_state(AppState::InWorld)));
    }
}

fn text_style(size: f32, color: Color) -> (TextFont, TextColor) {
    (
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

fn scene_text(
    text: &'static str,
    size: f32,
    color: Color,
) -> (Text, TextFont, TextColor, TextShadow) {
    let (font, text_color) = text_style(size, color);
    (
        Text::new(text),
        font,
        text_color,
        TextShadow {
            offset: Vec2::new(0.0, 2.0),
            color: SHADOW,
        },
    )
}

fn sliced(assets: &AssetServer, path: &'static str, border: f32) -> ImageNode {
    ImageNode {
        image: assets.load(path),
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(border),
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: 1.0,
        }),
        ..default()
    }
}

fn backdrop(assets: &AssetServer) -> ImageNode {
    ImageNode {
        image: assets.load(UI_BACKDROP),
        image_mode: NodeImageMode::Stretch,
        ..default()
    }
}

fn button_style(
    assets: &AssetServer,
    kind: ButtonKind,
    width: Val,
    flex_grow: f32,
    height: f32,
) -> (Node, ImageNode) {
    (
        Node {
            width,
            height: Val::Px(height),
            flex_grow,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        sliced(assets, kind.texture(), 8.0),
    )
}

fn button_label(
    kind: ButtonKind,
    text: &'static str,
    size: f32,
) -> (Text, TextFont, TextColor, TextShadow) {
    let (color, shadow) = match kind {
        ButtonKind::Gold => (TEXT_DARK, Color::NONE),
        _ => (TEXT_MAIN, Color::srgba(0.05, 0.08, 0.03, 0.8)),
    };
    let (font, text_color) = text_style(size, color);
    (
        Text::new(text),
        font,
        text_color,
        TextShadow {
            offset: Vec2::new(0.0, 2.0),
            color: shadow,
        },
    )
}

fn panel_text(panel: MenuPanel) -> (&'static str, &'static str) {
    match panel {
        MenuPanel::Options => (
            "OPTIONS",
            "CONTROLS\n\nWASD / Arrows   Move\nSpace   Jump\nLMB   Break block\nRMB   Place block\n1-9   Select hotbar slot\nR   Reset local world\nEsc   Back\n\nAudio plays through browser WebAudio.",
        ),
        MenuPanel::About => (
            "ABOUT",
            "BLOCKFOLK\n\nBuild. Farm. Trade. Own your world.\n\nOffline preview: local test items only, 1 block tall player, 2-tile reach and procedural worlds.\n\nNot connected to Solana yet.",
        ),
        MenuPanel::None => ("", ""),
    }
}

fn spawn_menu(mut commands: Commands, assets: Res<AssetServer>) {
    #[cfg(target_arch = "wasm32")]
    let _ = js_sys::eval("window.blockfolkReady && window.blockfolkReady()");
    commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            backdrop(&assets),
            BackgroundColor(Color::srgb(0.34, 0.72, 0.96)),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                right: Val::Px(24.0),
                ..default()
            })
            .with_children(|slot| {
                slot.spawn((
                    Button,
                    MenuButton::Login,
                    Node {
                        width: Val::Px(92.0),
                        height: Val::Px(36.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    sliced(&assets, UI_BUTTON_GOLD, 8.0),
                ))
                .with_child(button_label(ButtonKind::Gold, "LOGIN", 14.0));
            });

            root.spawn(Node {
                width: Val::Px(400.0),
                max_width: Val::Percent(90.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                ..default()
            })
            .with_children(|center| {
                center.spawn(scene_text("OFFLINE PREVIEW  |  LOCAL ONLY", 12.0, ACCENT));
                center.spawn((
                    Text::new("BLOCKFOLK"),
                    text_style(84.0, ACCENT),
                    TextShadow {
                        offset: Vec2::new(0.0, 6.0),
                        color: Color::srgba(0.22, 0.11, 0.03, 0.85),
                    },
                ));
                center.spawn(scene_text(
                    "Build. Farm. Trade. Own your world.",
                    18.0,
                    TEXT_MAIN,
                ));
                center.spawn((
                    Node {
                        width: Val::Px(280.0),
                        height: Val::Px(2.0),
                        margin: UiRect::vertical(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 0.94, 0.72, 0.55)),
                ));

                center
                    .spawn((
                        Button,
                        MenuButton::PlayOnline,
                        button_style(&assets, ButtonKind::Green, Val::Percent(100.0), 0.0, 54.0),
                    ))
                    .with_child(button_label(ButtonKind::Green, "PLAY ONLINE", 21.0));
                center
                    .spawn((
                        Button,
                        MenuButton::Options,
                        button_style(&assets, ButtonKind::Blue, Val::Percent(100.0), 0.0, 54.0),
                    ))
                    .with_child(button_label(ButtonKind::Blue, "OPTIONS", 19.0));
                center
                    .spawn((
                        Button,
                        MenuButton::About,
                        button_style(&assets, ButtonKind::Blue, Val::Percent(100.0), 0.0, 54.0),
                    ))
                    .with_child(button_label(ButtonKind::Blue, "ABOUT", 19.0));

                center.spawn(scene_text(
                    "Local test items only  |  Not connected to Solana",
                    11.0,
                    TEXT_MUTED,
                ));
            });

            root.spawn((
                InfoPanel,
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.04, 0.03, 0.62)),
                GlobalZIndex(20),
            ))
            .with_children(|overlay| {
                overlay
                    .spawn((
                        Node {
                            width: Val::Px(560.0),
                            max_width: Val::Percent(90.0),
                            ..default()
                        },
                        sliced(&assets, UI_PANEL_WOOD, 10.0),
                    ))
                    .with_children(|outer| {
                        outer
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::FlexStart,
                                row_gap: Val::Px(16.0),
                                padding: UiRect::axes(Val::Px(36.0), Val::Px(30.0)),
                                ..default()
                            })
                            .with_children(|card| {
                                card.spawn((
                                    Text::new(""),
                                    text_style(32.0, ACCENT),
                                    PanelTitle,
                                    TextShadow {
                                        offset: Vec2::new(0.0, 2.0),
                                        color: Color::srgba(0.1, 0.05, 0.02, 0.7),
                                    },
                                ));
                                card.spawn((Text::new(""), text_style(14.0, TEXT_MAIN), PanelBody));
                                card.spawn((
                                    Button,
                                    MenuButton::ClosePanel,
                                    button_style(
                                        &assets,
                                        ButtonKind::Blue,
                                        Val::Px(140.0),
                                        0.0,
                                        46.0,
                                    ),
                                ))
                                .with_child(button_label(
                                    ButtonKind::Blue,
                                    "CLOSE",
                                    15.0,
                                ));
                            });
                    });
            });
        });
}

fn despawn_menu(
    mut commands: Commands,
    roots: Query<Entity, With<MenuRoot>>,
    mut panel: ResMut<MenuPanel>,
) {
    panel.set_if_neq(MenuPanel::None);
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}

fn menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut panel: ResMut<MenuPanel>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        if *panel == MenuPanel::None {
            exit.write(AppExit::Success);
        } else {
            panel.set_if_neq(MenuPanel::None);
        }
    }
}

fn sync_info_panel(
    panel: Res<MenuPanel>,
    mut roots: Query<&mut Visibility, With<InfoPanel>>,
    mut titles: Query<&mut Text, (With<PanelTitle>, Without<PanelBody>)>,
    mut bodies: Query<&mut Text, (With<PanelBody>, Without<PanelTitle>)>,
) {
    if !panel.is_changed() {
        return;
    }
    let (title, body) = panel_text(*panel);
    for mut visibility in &mut roots {
        *visibility = if *panel == MenuPanel::None {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for mut text in &mut titles {
        text.0 = title.into();
    }
    for mut text in &mut bodies {
        text.0 = body.into();
    }
}

fn spawn_search(mut commands: Commands, name: Res<PreviewWorldName>, assets: Res<AssetServer>) {
    commands
        .spawn((
            SearchRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            backdrop(&assets),
            BackgroundColor(Color::srgb(0.34, 0.72, 0.96)),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(660.0),
                    max_width: Val::Percent(92.0),
                    ..default()
                },
                sliced(&assets, UI_PANEL_WOOD, 10.0),
            ))
            .with_children(|outer| {
                outer
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        row_gap: Val::Px(14.0),
                        padding: UiRect::axes(Val::Px(36.0), Val::Px(30.0)),
                        ..default()
                    })
                    .with_children(|card| {
                        card.spawn(scene_text("SEARCH WORLD", 44.0, ACCENT));
                        card.spawn(scene_text("Find a world by name", 15.0, TEXT_MAIN));
                        card.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(2.0),
                                margin: UiRect::vertical(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.24, 0.13, 0.05, 0.55)),
                        ));
                        card.spawn(scene_text("WORLD NAME", 12.0, TEXT_MUTED));
                        card.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(58.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            sliced(&assets, UI_INPUT_DARK, 8.0),
                        ))
                        .with_child((
                            Text::new(menu_name(&name.0)),
                            text_style(26.0, ACCENT),
                            MenuText,
                        ));
                        card.spawn(scene_text(
                            "Type A-Z / 0-9 to search  |  Backspace to delete",
                            12.0,
                            TEXT_MUTED,
                        ));

                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(12.0),
                            margin: UiRect::top(Val::Px(6.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Button,
                                MenuButton::Enter,
                                button_style(&assets, ButtonKind::Green, Val::Auto, 1.0, 54.0),
                            ))
                            .with_child(button_label(
                                ButtonKind::Green,
                                "ENTER WORLD  >  Enter",
                                17.0,
                            ));
                            row.spawn((
                                Button,
                                MenuButton::Back,
                                button_style(&assets, ButtonKind::Blue, Val::Px(160.0), 0.0, 54.0),
                            ))
                            .with_child(button_label(
                                ButtonKind::Blue,
                                "BACK  |  Esc",
                                16.0,
                            ));
                        });

                        card.spawn(scene_text(
                            "Local preview only  |  Not connected to Solana",
                            11.0,
                            TEXT_MUTED,
                        ));
                    });
            });
        });
}

fn despawn_search(mut commands: Commands, roots: Query<Entity, With<SearchRoot>>) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}

fn menu_name(name: &str) -> String {
    format!("{name}_")
}

fn update_search_text(name: Res<PreviewWorldName>, mut texts: Query<&mut Text, With<MenuText>>) {
    if !name.is_changed() {
        return;
    }
    let label = menu_name(&name.0);
    for mut text in &mut texts {
        text.0 = label.clone();
    }
}

fn search_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut keyboard: MessageReader<KeyboardInput>,
    mut name: ResMut<PreviewWorldName>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let mut typed = false;
    for event in keyboard.read() {
        if event.state != ButtonState::Pressed || event.repeat {
            continue;
        }
        if let Key::Character(text) = &event.logical_key {
            for ch in text.chars() {
                let upper = ch.to_ascii_uppercase();
                if (upper.is_ascii_uppercase() || upper.is_ascii_digit())
                    && name.0.len() < MAX_WORLD_NAME_LEN
                {
                    name.0.push(upper);
                    typed = true;
                }
            }
        }
    }
    if keys.just_pressed(KeyCode::Backspace) && name.0.pop().is_some() {
        typed = true;
    }
    if typed {
        play_sfx("type");
    }
    if keys.just_pressed(KeyCode::Enter) && WorldName::parse(&name.0).is_ok() {
        play_sfx("confirm");
        next_state.set(AppState::InWorld);
    }
    if keys.just_pressed(KeyCode::Escape) {
        play_sfx("type");
        next_state.set(AppState::Menu);
    }
}

fn on_menu_button(
    activate: On<Activate>,
    buttons: Query<&MenuButton>,
    name: Res<PreviewWorldName>,
    mut panel: ResMut<MenuPanel>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    match *button {
        MenuButton::PlayOnline => {
            play_sfx("confirm");
            next_state.set(AppState::SearchWorld);
        }
        MenuButton::Options => {
            panel.set_if_neq(MenuPanel::Options);
        }
        MenuButton::About => {
            panel.set_if_neq(MenuPanel::About);
        }
        MenuButton::ClosePanel => {
            panel.set_if_neq(MenuPanel::None);
        }
        MenuButton::Login => {}
        MenuButton::Back => {
            play_sfx("type");
            next_state.set(AppState::Menu);
        }
        MenuButton::Enter if WorldName::parse(&name.0).is_ok() => {
            play_sfx("confirm");
            next_state.set(AppState::InWorld);
        }
        MenuButton::Enter => {}
    }
}

fn reset_offline_state(
    world: &mut WorldState,
    player: &mut PlayerView,
    inventory: &mut InventoryState,
    name: &str,
) {
    let _ = world.reset(name, PREVIEW_GENERATION);
    player.state = PlayerState::spawn();
    *inventory = InventoryState::default();
}

fn enter_world(
    mut commands: Commands,
    name: Res<PreviewWorldName>,
    mut world: ResMut<WorldState>,
    mut player: ResMut<PlayerView>,
    mut inventory: ResMut<InventoryState>,
) {
    reset_offline_state(&mut world, &mut player, &mut inventory, &name.0);
    commands
        .spawn((
            OfflineHud,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(14.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.18, 0.1, 0.05, 0.88)),
            BorderColor::all(Color::srgb(0.82, 0.62, 0.32)),
            BoxShadow::new(
                Color::srgba(0.02, 0.01, 0.0, 0.6),
                Val::Px(2.0),
                Val::Px(2.0),
                Val::Px(0.0),
                Val::Px(0.0),
            ),
        ))
        .with_child((
            Text::new(format!(
                "{}  |  OFFLINE  |  WASD move  |  Space jump  |  Click use  |  1-9 items  |  0/H hand  |  E/click door exit  |  Scroll zoom  |  R reset  |  Esc search",
                name.0
            )),
            text_style(13.0, TEXT_MAIN),
            TextShadow {
                offset: Vec2::new(0.0, 1.0),
                color: SHADOW,
            },
        ));
}

fn leave_world(mut commands: Commands, hud: Query<Entity, With<OfflineHud>>) {
    for entity in &hud {
        commands.entity(entity).despawn();
    }
}

fn world_controls(
    keys: Res<ButtonInput<KeyCode>>,
    name: Res<PreviewWorldName>,
    mut next_state: ResMut<NextState<AppState>>,
    mut world: ResMut<WorldState>,
    mut player: ResMut<PlayerView>,
    mut inventory: ResMut<InventoryState>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::SearchWorld);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        reset_offline_state(&mut world, &mut player, &mut inventory, &name.0);
    }
}
