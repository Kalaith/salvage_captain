//! Coordinator-owned cargo selection and a reversible move until placement succeeds.

use super::Game;
use crate::data::{GameData, GridPosition};
use crate::state::{CargoStatus, GameSession, GameState, StateTransition};
use crate::ui::decision_panel::navigation::{ManifestPage, PAGE_SIZE};
use crate::ui::UiAction;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InventorySelection {
    selected_id: Option<String>,
    move_rotation: Option<u8>,
}

impl InventorySelection {
    pub fn selected_id(&self) -> Option<&str> {
        self.selected_id.as_deref()
    }

    pub fn moving_id(&self) -> Option<&str> {
        self.move_rotation.and(self.selected_id.as_deref())
    }

    pub fn move_rotation(&self) -> Option<u8> {
        self.move_rotation
    }

    pub fn normalize(&mut self, session: &GameSession, page: &mut ManifestPage) {
        page.index = page.current(session.inventory_cargo().count());
        let mut visible = session
            .inventory_cargo()
            .skip(page.index * PAGE_SIZE)
            .take(PAGE_SIZE);
        let first = visible.next().map(|cargo| cargo.object_id.as_str());
        let selected_visible = first == self.selected_id()
            || visible.any(|cargo| Some(cargo.object_id.as_str()) == self.selected_id());
        if !selected_visible {
            self.selected_id = first.map(str::to_owned);
            self.move_rotation = None;
        }
    }

    pub fn select(&mut self, object_id: &str, session: &GameSession, page: ManifestPage) {
        if self.move_rotation.is_none()
            && session
                .inventory_cargo()
                .skip(page.current(session.inventory_cargo().count()) * PAGE_SIZE)
                .take(PAGE_SIZE)
                .any(|cargo| cargo.object_id == object_id)
        {
            self.selected_id = Some(object_id.to_owned());
        }
    }

    pub fn turn_page(&mut self, next: bool, session: &GameSession, page: &mut ManifestPage) {
        if self.move_rotation.is_none() {
            page.turn(next, session.inventory_cargo().count());
            self.normalize(session, page);
        }
    }

    pub fn begin_move(&mut self, object_id: &str, session: &GameSession) -> bool {
        if self.move_rotation.is_some() || self.selected_id() != Some(object_id) {
            return false;
        }
        let Some(cargo) = session
            .inventory_cargo()
            .find(|cargo| cargo.object_id == object_id)
        else {
            return false;
        };
        self.move_rotation = Some(cargo.rotation % 2);
        true
    }

    pub fn rotate_move(&mut self, data: &GameData) {
        if let Some(rotation) = self.move_rotation {
            if self
                .selected_id()
                .and_then(|id| data.salvage_objects.get(id))
                .is_some_and(|object| object.rotatable)
            {
                self.move_rotation = Some((rotation + 1) % 2);
            }
        }
    }

    pub fn place_move(
        &mut self,
        session: &mut GameSession,
        position: GridPosition,
        data: &GameData,
    ) -> Option<Result<String, String>> {
        let rotation = self.move_rotation?;
        let object_id = self.selected_id()?;
        let result = session.place_cargo(object_id, position, rotation, data);
        if result.is_ok() {
            self.move_rotation = None;
        }
        Some(result)
    }

    pub fn cancel_move(&mut self) {
        self.move_rotation = None;
    }
}

impl Game {
    pub(super) fn apply_packing_action(&mut self, action: &UiAction) -> bool {
        if matches!(action, UiAction::ReturnWithHaul) {
            if self.inventory.moving_id().is_none() {
                self.return_with_haul();
            }
            return true;
        }
        if !matches!(
            action,
            UiAction::SelectInventoryItem(_)
                | UiAction::BeginDrag(_)
                | UiAction::DropDragged(_)
                | UiAction::CancelDrag
                | UiAction::Rotate(_)
                | UiAction::Discard(_)
                | UiAction::LeaveAll
                | UiAction::ReturnToWorkspace
        ) {
            return false;
        }
        if self.state != GameState::CargoInventory {
            return true;
        }
        self.inventory
            .normalize(&self.session, &mut self.manifest_page);
        if self.inventory.moving_id().is_some()
            && !matches!(
                action,
                UiAction::DropDragged(_) | UiAction::CancelDrag | UiAction::Rotate(_)
            )
        {
            return true;
        }
        match action {
            UiAction::SelectInventoryItem(id) => {
                self.inventory.select(id, &self.session, self.manifest_page)
            }
            UiAction::BeginDrag(id) => {
                if self.inventory.begin_move(id, &self.session) {
                    self.feedback.clear();
                }
            }
            UiAction::DropDragged(position) => {
                if let Some(result) =
                    self.inventory
                        .place_move(&mut self.session, *position, &self.data)
                {
                    match result {
                        Ok(message) => {
                            self.session.lessons.moved_cargo = true;
                            self.receipt(message);
                        }
                        Err(error) => self.note_error(error),
                    }
                }
            }
            UiAction::CancelDrag => {
                self.inventory.cancel_move();
                self.receipt(self.data.salvage_ui.inventory_copy.move_cancelled.clone());
            }
            UiAction::Rotate(id) if self.inventory.selected_id() == Some(id.as_str()) => {
                if self.inventory.moving_id().is_some() {
                    self.inventory.rotate_move(&self.data);
                } else {
                    match self.session.rotate_cargo(id, &self.data) {
                        Ok(message) => self.receipt(message),
                        Err(error) => self.note_error(error),
                    }
                }
            }
            UiAction::Discard(id) if self.inventory.selected_id() == Some(id.as_str()) => {
                match self.session.set_cargo_status(id, CargoStatus::Discarded) {
                    Ok(message) => self.receipt(message),
                    Err(error) => self.note_error(error),
                }
            }
            UiAction::LeaveAll => match self.session.leave_all_pending() {
                Ok(()) => self.receipt(self.data.salvage_ui.inventory_copy.left_pending.clone()),
                Err(error) => self.note_error(error),
            },
            UiAction::ReturnToWorkspace if self.session.expedition.is_some() => {
                self.transition(StateTransition::ToSalvageWorkspace);
            }
            _ => {}
        }
        if self.state == GameState::CargoInventory {
            self.inventory
                .normalize(&self.session, &mut self.manifest_page);
        }
        true
    }
}
