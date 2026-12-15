use game_protocol::{INVENTORY_SLOTS, ITEM_NONE, MAX_STACK_QUANTITY};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemStack {
    pub item: u16,
    pub quantity: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryError {
    InvalidSlot,
    InvalidItem,
    InvalidQuantity,
    Full,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inventory {
    slots: [ItemStack; INVENTORY_SLOTS],
    selected: usize,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            slots: [ItemStack::default(); INVENTORY_SLOTS],
            selected: 0,
        }
    }

    pub fn slots(&self) -> &[ItemStack; INVENTORY_SLOTS] {
        &self.slots
    }

    pub fn selected_slot(&self) -> usize {
        self.selected
    }

    pub fn selected_stack(&self) -> ItemStack {
        self.slots[self.selected]
    }

    pub fn select(&mut self, slot: usize) -> Result<(), InventoryError> {
        if slot >= INVENTORY_SLOTS {
            return Err(InventoryError::InvalidSlot);
        }
        self.selected = slot;
        Ok(())
    }

    pub fn add(&mut self, item: u16, quantity: u16) -> Result<(), InventoryError> {
        if item == ITEM_NONE {
            return Err(InventoryError::InvalidItem);
        }
        if quantity == 0 {
            return Err(InventoryError::InvalidQuantity);
        }
        let capacity: u32 = self
            .slots
            .iter()
            .map(|stack| {
                if stack.item == item {
                    u32::from(MAX_STACK_QUANTITY - stack.quantity)
                } else if stack.item == ITEM_NONE {
                    u32::from(MAX_STACK_QUANTITY)
                } else {
                    0
                }
            })
            .sum();
        if capacity < u32::from(quantity) {
            return Err(InventoryError::Full);
        }
        let mut remaining = quantity;
        for stack in self.slots.iter_mut() {
            if remaining == 0 {
                break;
            }
            if stack.item == item || stack.item == ITEM_NONE {
                if stack.item == ITEM_NONE {
                    stack.item = item;
                    stack.quantity = 0;
                }
                let space = MAX_STACK_QUANTITY - stack.quantity;
                let take = space.min(remaining);
                stack.quantity += take;
                remaining -= take;
            }
        }
        Ok(())
    }

    pub fn consume_from_slot(&mut self, slot: usize, quantity: u16) -> Result<u16, InventoryError> {
        if slot >= INVENTORY_SLOTS {
            return Err(InventoryError::InvalidSlot);
        }
        if quantity == 0 {
            return Err(InventoryError::InvalidQuantity);
        }
        let stack = &mut self.slots[slot];
        if stack.item == ITEM_NONE || stack.quantity < quantity {
            return Err(InventoryError::InvalidQuantity);
        }
        stack.quantity -= quantity;
        let item = stack.item;
        if stack.quantity == 0 {
            *stack = ItemStack::default();
        }
        Ok(item)
    }

    pub fn consume_selected(&mut self, quantity: u16) -> Result<u16, InventoryError> {
        self.consume_from_slot(self.selected, quantity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game_protocol::{ITEM_DIRT, ITEM_ROCK};

    #[test]
    fn stacks_fill_existing_then_empty_slots() {
        let mut inventory = Inventory::new();
        inventory.add(ITEM_DIRT, 80).unwrap();
        inventory.add(ITEM_DIRT, 50).unwrap();
        assert_eq!(
            inventory.slots()[0],
            ItemStack {
                item: ITEM_DIRT,
                quantity: 99
            }
        );
        assert_eq!(
            inventory.slots()[1],
            ItemStack {
                item: ITEM_DIRT,
                quantity: 31
            }
        );
        assert_eq!(inventory.slots()[2].item, ITEM_NONE);
    }

    #[test]
    fn full_inventory_rejects_atomically() {
        let mut inventory = Inventory::new();
        for _ in 0..INVENTORY_SLOTS {
            inventory.add(ITEM_ROCK, MAX_STACK_QUANTITY).unwrap();
        }
        let before = inventory.clone();
        assert_eq!(inventory.add(ITEM_DIRT, 1), Err(InventoryError::Full));
        assert_eq!(inventory, before);
    }

    #[test]
    fn invalid_slots_items_and_quantities_are_rejected() {
        let mut inventory = Inventory::new();
        assert_eq!(
            inventory.select(INVENTORY_SLOTS),
            Err(InventoryError::InvalidSlot)
        );
        assert_eq!(
            inventory.add(ITEM_NONE, 1),
            Err(InventoryError::InvalidItem)
        );
        assert_eq!(
            inventory.add(ITEM_DIRT, 0),
            Err(InventoryError::InvalidQuantity)
        );
        assert_eq!(
            inventory.consume_selected(1),
            Err(InventoryError::InvalidQuantity)
        );
        inventory.add(ITEM_DIRT, 5).unwrap();
        assert_eq!(
            inventory.consume_selected(6),
            Err(InventoryError::InvalidQuantity)
        );
        assert_eq!(inventory.consume_selected(5), Ok(ITEM_DIRT));
        assert_eq!(inventory.slots()[0].item, ITEM_NONE);
        assert_eq!(
            inventory.add(ITEM_DIRT, u16::MAX),
            Err(InventoryError::Full)
        );
    }

    #[test]
    fn selection_bounds_are_checked() {
        let mut inventory = Inventory::new();
        inventory.select(8).unwrap();
        assert_eq!(inventory.selected_slot(), 8);
        inventory.select(9).unwrap_err();
    }
}
