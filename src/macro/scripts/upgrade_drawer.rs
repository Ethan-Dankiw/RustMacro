use crate::r#macro::traits::{GenericMacro, KeyboardRef, MacroAction, MouseRef};
use anyhow::Result;
use input_linux::Key;
use crate::common::utils::sleep;

pub struct UpgradeDrawerMacro;

impl GenericMacro for UpgradeDrawerMacro {
    fn macro_name(&self) -> &'static str {
        "UpgradeDrawer"
    }

    fn trigger_key(&self) -> Key {
        Key::F16
    }

    fn action_type(&self) -> MacroAction {
        MacroAction::ONCE
    }

    fn execute(&self, keyboard_ref: KeyboardRef, mouse_ref: MouseRef) -> Result<()> {
        // Select slot 5
        if let Ok(keyboard) = keyboard_ref.lock() {
            keyboard.key_hold(Key::Num5, 100)?;
        }

        // Wait a bit for the key to be pressed
        sleep(500);

        // Left click
        if let Ok(mouse) = mouse_ref.lock() {
            mouse.click_hold(Key::ButtonLeft, 10)?;
        }

        // Indicate successful macro execution
        Ok(())
    }
}
