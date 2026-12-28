use bevy::ecs::observer::On;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui::Val2;
use bevy::ui_widgets::{Activate, Button};
use game_core::{Inventory, InventoryError};
use game_protocol::{
    INVENTORY_SLOTS, ITEM_DIRT, ITEM_DIRT_SEED, ITEM_LAVA, ITEM_NONE, ITEM_ROCK, MAX_STACK_QUANTITY,
};

use super::DIRT_SEED_TEXTURE;

const DIRT_ICON: &str = "textures/features/world/dirt_mask_0.png";
const ROCK_ICON: &str = "textures/features/world/rock_0.png";
const LAVA_ICON: &str = "textures/features/world/lava_0.png";
const UI_PANEL_WOOD: &str = "textures/shared/ui_panel_wood.png";
const HAND_ICON: &str = "textures/features/inventory/hand.png";

#[derive(Resource)]
pub struct InventoryState {
    inventory: Inventory,
    hand_active: bool,
}

impl Default for InventoryState {
    fn default() -> Self {
        let mut inventory = Inventory::new();
        let _ = inventory.add(ITEM_DIRT, 24);
        let _ = inventory.add(ITEM_ROCK, 24);
        let _ = inventory.add(ITEM_LAVA, 12);
        let _ = inventory.add(ITEM_DIRT_SEED, 5);
        Self {
            inventory,
            hand_active: true,
        }
    }
}

impl InventoryState {
    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    pub fn inventory_mut(&mut self) -> &mut Inventory {
        &mut self.inventory
    }

    pub fn selected_slot(&self) -> usize {
        self.inventory.selected_slot()
    }

    pub fn selected_stack(&self) -> game_core::ItemStack {
        self.inventory.selected_stack()
    }

    pub fn hand_active(&self) -> bool {
        self.hand_active
    }

    pub fn select_hand(&mut self) {
        self.hand_active = true;
    }

    pub fn select(&mut self, slot: usize) -> Result<(), InventoryError> {
        self.inventory.select(slot)?;
        self.hand_active = false;
        Ok(())
    }
}

#[derive(Resource)]
struct ItemIcons {
    dirt: Handle<Image>,
    rock: Handle<Image>,
    lava: Handle<Image>,
    seed: Handle<Image>,
}

impl ItemIcons {
    fn for_item(&self, item: u16) -> Option<&Handle<Image>> {
        match item {
            ITEM_DIRT => Some(&self.dirt),
            ITEM_ROCK => Some(&self.rock),
            ITEM_LAVA => Some(&self.lava),
            ITEM_DIRT_SEED => Some(&self.seed),
            _ => None,
        }
    }
}

#[derive(Component)]
struct HotbarSlot(usize);

#[derive(Component)]
struct HotbarIcon(usize);

#[derive(Component)]
struct HotbarQuantity(usize);

#[derive(Component)]
struct HotbarSelectedName;

pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryState>()
            .add_observer(on_hotbar_click)
            .add_systems(PostStartup, spawn_hotbar)
            .add_systems(Update, (select_hotbar, update_hotbar).chain());
    }
}

fn item_label(item: u16) -> &'static str {
    match item {
        ITEM_DIRT => "DIRT",
        ITEM_ROCK => "ROCK",
        ITEM_LAVA => "LAVA",
        ITEM_DIRT_SEED => "DIRT SEED",
        ITEM_NONE => "",
        _ => "?",
    }
}

fn spawn_hotbar(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(ItemIcons {
        dirt: assets.load(DIRT_ICON),
        rock: assets.load(ROCK_ICON),
        lava: assets.load(LAVA_ICON),
        seed: assets.load(DIRT_SEED_TEXTURE),
    });
    let hand_icon = assets.load(HAND_ICON);

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(10.0)),
                ..default()
            },
            // Below the menu/search overlay (z 10) but above the world canvas.
            GlobalZIndex(5),
        ))
        .with_children(|root| {
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|center| {
                center.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(15.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.97, 0.86)),
                    TextShadow {
                        offset: Vec2::new(0.0, 2.0),
                        color: Color::srgba(0.06, 0.04, 0.02, 0.85),
                    },
                    HotbarSelectedName,
                ));

                center
                    .spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(8.0)),
                            ..default()
                        },
                        ImageNode {
                            image: assets.load(UI_PANEL_WOOD),
                            image_mode: NodeImageMode::Sliced(TextureSlicer {
                                border: BorderRect::all(10.0),
                                center_scale_mode: SliceScaleMode::Stretch,
                                sides_scale_mode: SliceScaleMode::Stretch,
                                max_corner_scale: 1.0,
                            }),
                            ..default()
                        },
                        BoxShadow::new(
                            Color::srgba(0.02, 0.01, 0.0, 0.55),
                            Val::Px(3.0),
                            Val::Px(4.0),
                            Val::Px(0.0),
                            Val::Px(0.0),
                        ),
                    ))
                    .with_children(|bar| {
                        bar.spawn(Node {
                            column_gap: Val::Px(4.0),
                            align_items: AlignItems::FlexEnd,
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                HotbarSlot(INVENTORY_SLOTS),
                                Button,
                                Node {
                                    width: Val::Px(54.0),
                                    height: Val::Px(54.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(3.0)),
                                    border_radius: BorderRadius::all(Val::Px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.18, 0.1, 0.05, 0.92)),
                                BorderColor::all(Color::srgb(0.32, 0.18, 0.09)),
                                BoxShadow::new(
                                    Color::srgba(0.02, 0.01, 0.0, 0.6),
                                    Val::Px(2.0),
                                    Val::Px(3.0),
                                    Val::Px(0.0),
                                    Val::Px(0.0),
                                ),
                                UiTransform::default(),
                            ))
                            .with_children(|cell| {
                                cell.spawn((
                                    ImageNode {
                                        image: hand_icon.clone(),
                                        ..default()
                                    },
                                    Node {
                                        width: Val::Px(36.0),
                                        height: Val::Px(36.0),
                                        ..default()
                                    },
                                ));
                                cell.spawn((
                                    Text::new("USE"),
                                    TextFont {
                                        font_size: FontSize::Px(8.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgba(1.0, 0.94, 0.78, 0.65)),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(3.0),
                                        bottom: Val::Px(1.0),
                                        ..default()
                                    },
                                ));
                            });
                            for slot in 0..INVENTORY_SLOTS {
                                row.spawn((
                                    HotbarSlot(slot),
                                    Button,
                                    Node {
                                        width: Val::Px(54.0),
                                        height: Val::Px(54.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(3.0)),
                                        border_radius: BorderRadius::all(Val::Px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.18, 0.1, 0.05, 0.92)),
                                    BorderColor::all(Color::srgb(0.32, 0.18, 0.09)),
                                    BoxShadow::new(
                                        Color::srgba(0.02, 0.01, 0.0, 0.6),
                                        Val::Px(2.0),
                                        Val::Px(2.0),
                                        Val::Px(0.0),
                                        Val::Px(0.0),
                                    ),
                                    UiTransform::default(),
                                ))
                                .with_children(|cell| {
                                    cell.spawn((
                                        HotbarIcon(slot),
                                        ImageNode::default(),
                                        Node {
                                            width: Val::Px(36.0),
                                            height: Val::Px(36.0),
                                            ..default()
                                        },
                                    ));
                                    cell.spawn((
                                        HotbarQuantity(slot),
                                        Text::new(""),
                                        TextFont {
                                            font_size: FontSize::Px(12.0),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(1.0, 0.97, 0.86)),
                                        TextShadow {
                                            offset: Vec2::new(0.0, 1.0),
                                            color: Color::srgba(0.02, 0.01, 0.0, 0.95),
                                        },
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: Val::Px(3.0),
                                            bottom: Val::Px(1.0),
                                            ..default()
                                        },
                                    ));
                                    cell.spawn((
                                        Text::new(format!("{}", slot + 1)),
                                        TextFont {
                                            font_size: FontSize::Px(9.0),
                                            ..default()
                                        },
                                        TextColor(Color::srgba(1.0, 0.94, 0.78, 0.5)),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(3.0),
                                            top: Val::Px(1.0),
                                            ..default()
                                        },
                                    ));
                                });
                            }
                        });
                    });
            });
        });
}

fn on_hotbar_click(
    activate: On<Activate>,
    slots: Query<&HotbarSlot>,
    mut inventory: ResMut<InventoryState>,
) {
    if let Ok(slot) = slots.get(activate.entity) {
        if slot.0 >= INVENTORY_SLOTS {
            inventory.select_hand();
        } else {
            let _ = inventory.select(slot.0);
        }
    }
}

fn select_hotbar(keys: Res<ButtonInput<KeyCode>>, mut inventory: ResMut<InventoryState>) {
    let codes = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    for (slot, code) in codes.iter().enumerate() {
        if keys.just_pressed(*code) {
            let _ = inventory.select(slot);
        }
    }
    if keys.just_pressed(KeyCode::Digit0) || keys.just_pressed(KeyCode::KeyH) {
        inventory.select_hand();
    }
}

fn update_hotbar(
    inventory: Res<InventoryState>,
    icons: Res<ItemIcons>,
    mut icons_q: Query<(&HotbarIcon, &mut ImageNode)>,
    mut quantities: Query<(&HotbarQuantity, &mut Text)>,
    mut slots: Query<(
        &HotbarSlot,
        &mut BackgroundColor,
        &mut BorderColor,
        &mut UiTransform,
    )>,
    mut selected_name: Query<&mut Text, (With<HotbarSelectedName>, Without<HotbarQuantity>)>,
) {
    let selected = inventory.selected_slot();
    let hand_active = inventory.hand_active();
    let empty_icon = ImageNode::default().image;
    for (slot, mut image) in &mut icons_q {
        image.image = match icons.for_item(inventory.inventory().slots()[slot.0].item) {
            Some(handle) => handle.clone(),
            None => empty_icon.clone(),
        };
    }
    for (quantity, mut text) in &mut quantities {
        let stack = inventory.inventory().slots()[quantity.0];
        text.0 = if stack.item == ITEM_NONE {
            String::new()
        } else {
            stack.quantity.min(MAX_STACK_QUANTITY).to_string()
        };
    }
    for (slot, mut bg, mut border, mut transform) in &mut slots {
        let active = if slot.0 >= INVENTORY_SLOTS {
            hand_active
        } else {
            !hand_active && slot.0 == selected
        };
        if active {
            *bg = BackgroundColor(Color::srgb(0.46, 0.3, 0.12));
            *border = BorderColor::all(Color::srgb(1.0, 0.86, 0.36));
            transform.translation = Val2::new(Val::ZERO, Val::Px(-6.0));
        } else {
            *bg = BackgroundColor(Color::srgba(0.18, 0.1, 0.05, 0.92));
            *border = BorderColor::all(Color::srgb(0.32, 0.18, 0.09));
            transform.translation = Val2::ZERO;
        }
    }
    let stack = inventory.selected_stack();
    let label = if hand_active {
        "HAND  |  BREAK / HARVEST".to_string()
    } else {
        match stack.item {
            ITEM_NONE => String::new(),
            item => format!(
                "{}  x{}",
                item_label(item),
                stack.quantity.min(MAX_STACK_QUANTITY)
            ),
        }
    };
    for mut text in &mut selected_name {
        text.0 = label.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_is_default_and_item_selection_switches_tool() {
        let mut state = InventoryState::default();
        assert!(state.hand_active());
        state.select(3).unwrap();
        assert!(!state.hand_active());
        assert_eq!(state.selected_slot(), 3);
        state.select_hand();
        assert!(state.hand_active());
    }
}
