use bevy::prelude::*;
use bevy::text::FontSize;
use game_core::{Inventory, InventoryError};
use game_protocol::{
    INVENTORY_SLOTS, ITEM_DIRT, ITEM_DIRT_SEED, ITEM_LAVA, ITEM_NONE, ITEM_ROCK, MAX_STACK_QUANTITY,
};

#[derive(Resource)]
pub struct InventoryState {
    inventory: Inventory,
}

impl Default for InventoryState {
    fn default() -> Self {
        let mut inventory = Inventory::new();
        let _ = inventory.add(ITEM_DIRT, 24);
        let _ = inventory.add(ITEM_ROCK, 24);
        let _ = inventory.add(ITEM_LAVA, 12);
        Self { inventory }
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

    pub fn select(&mut self, slot: usize) -> Result<(), InventoryError> {
        self.inventory.select(slot)
    }
}

#[derive(Component)]
struct HotbarRoot;

#[derive(Component)]
struct HotbarSlotLabel(usize);

#[derive(Component)]
struct HotbarSlot(usize);

pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryState>()
            .add_systems(PostStartup, spawn_hotbar)
            .add_systems(Update, (select_hotbar, update_hotbar_labels).chain());
    }
}

fn item_label(item: u16) -> &'static str {
    match item {
        ITEM_DIRT => "DIRT",
        ITEM_ROCK => "ROCK",
        ITEM_LAVA => "LAVA",
        ITEM_DIRT_SEED => "SEED",
        ITEM_NONE => "---",
        _ => "?",
    }
}

fn spawn_hotbar(mut commands: Commands) {
    commands
        .spawn((
            HotbarRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::FlexStart,
                padding: UiRect {
                    left: Val::Px(16.0),
                    bottom: Val::Px(16.0),
                    ..default()
                },
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn(Node {
                column_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|parent| {
                for slot in 0..INVENTORY_SLOTS {
                    parent
                        .spawn((
                            HotbarSlot(slot),
                            Node {
                                width: Val::Px(76.0),
                                height: Val::Px(50.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.18, 0.1, 0.05, 0.9)),
                            BorderColor::all(Color::srgb(0.32, 0.18, 0.09)),
                            BoxShadow::new(
                                Color::srgba(0.02, 0.01, 0.0, 0.6),
                                Val::Px(2.0),
                                Val::Px(2.0),
                                Val::Px(0.0),
                                Val::Px(0.0),
                            ),
                        ))
                        .with_children(|cell| {
                            cell.spawn((
                                Text::new("---"),
                                TextFont {
                                    font_size: FontSize::Px(12.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(1.0, 0.97, 0.86)),
                                TextShadow {
                                    offset: Vec2::new(0.0, 1.0),
                                    color: Color::srgba(0.06, 0.04, 0.02, 0.7),
                                },
                                HotbarSlotLabel(slot),
                            ));
                        });
                }
            });
        });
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
}

fn update_hotbar_labels(
    inventory: Res<InventoryState>,
    mut labels: Query<(&HotbarSlotLabel, &mut Text)>,
    mut slots: Query<(&HotbarSlot, &mut BackgroundColor, &mut BorderColor)>,
) {
    let selected = inventory.selected_slot();
    for (label, mut text) in &mut labels {
        let stack = inventory.inventory().slots()[label.0];
        let marker = if label.0 == selected { ">" } else { " " };
        let quantity = if stack.item == ITEM_NONE {
            0
        } else {
            stack.quantity.min(MAX_STACK_QUANTITY)
        };
        text.0 = format!("{marker}{} {}", item_label(stack.item), quantity);
    }
    for (slot, mut bg, mut border) in &mut slots {
        if slot.0 == selected {
            *bg = BackgroundColor(Color::srgb(0.42, 0.27, 0.11));
            *border = BorderColor::all(Color::srgb(1.0, 0.84, 0.32));
        } else {
            *bg = BackgroundColor(Color::srgba(0.18, 0.1, 0.05, 0.9));
            *border = BorderColor::all(Color::srgb(0.32, 0.18, 0.09));
        }
    }
}
