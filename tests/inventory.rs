//! Inventory filtering and navigation after cargo is dropped.

use salvage_captain::data::GameData;
use salvage_captain::data::GridPosition;
use salvage_captain::game::inventory::InventorySelection;
use salvage_captain::state::{CargoItem, CargoStatus, GameSession};
use salvage_captain::ui::decision_panel::navigation::ManifestPage;

#[test]
fn inventory_excludes_cargo_no_longer_aboard_and_retains_legacy_unplaced_items() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);
    assert_eq!(session.inventory_cargo().count(), 0);
    session.begin_expedition("merchant_wreck", &data).unwrap();
    session.expedition.as_mut().unwrap().cargo = [
        CargoStatus::Packed,
        CargoStatus::Pending,
        CargoStatus::LeftBehind,
        CargoStatus::Discarded,
        CargoStatus::Lost,
    ]
    .into_iter()
    .enumerate()
    .map(|(index, status)| CargoItem {
        object_id: index.to_string(),
        status,
        position: None,
        rotation: 0,
    })
    .collect();
    let visible: Vec<_> = session
        .inventory_cargo()
        .map(|cargo| cargo.status)
        .collect();
    assert_eq!(visible, [CargoStatus::Packed, CargoStatus::Pending]);
    session.leave_all_pending().unwrap();
    assert_eq!(session.inventory_cargo().count(), 1);
}

#[test]
fn dropping_the_last_cargo_on_a_page_keeps_remaining_inventory_and_return_available() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);
    session.begin_expedition("merchant_wreck", &data).unwrap();
    session.cargo_bay_level = 1;
    for object_id in [
        "industrial_battery",
        "navigation_computer",
        "medical_supplies",
        "trade_crate",
    ] {
        session.expedition.as_mut().unwrap().cargo.push(CargoItem {
            object_id: object_id.to_owned(),
            status: CargoStatus::Pending,
            position: None,
            rotation: 0,
        });
        session.auto_place(object_id, &data).unwrap();
    }
    let mut page = ManifestPage::default();
    let mut selection = InventorySelection::default();
    selection.normalize(&session, &mut page);
    selection.turn_page(true, &session, &mut page);
    assert_eq!(page.current(session.inventory_cargo().count()), 1);
    assert_eq!(selection.selected_id(), Some("trade_crate"));
    session
        .set_cargo_status("trade_crate", CargoStatus::Discarded)
        .unwrap();
    selection.normalize(&session, &mut page);
    assert_eq!(page.current(session.inventory_cargo().count()), 0);
    assert_eq!(selection.selected_id(), Some("industrial_battery"));
    assert_eq!(session.inventory_cargo().count(), 3);
    assert_eq!(session.pending_count(), 0);
    session.finish_packing(&data).unwrap();
    assert!(session.expedition.is_none());
}

#[test]
fn selecting_and_paging_keep_one_visible_cargo_id_and_ignore_unavailable_rows() {
    let data = GameData::load().unwrap();
    let mut session = pending_inventory(&data);
    let mut page = ManifestPage::default();
    let mut selection = InventorySelection::default();
    selection.normalize(&session, &mut page);
    selection.select("medical_supplies", &session, page);
    assert_eq!(selection.selected_id(), Some("medical_supplies"));
    session.expedition.as_mut().unwrap().cargo.swap(0, 2);
    selection.normalize(&session, &mut page);
    assert_eq!(selection.selected_id(), Some("medical_supplies"));
    selection.select("trade_crate", &session, page);
    selection.select("missing_cargo", &session, page);
    assert_eq!(selection.selected_id(), Some("medical_supplies"));
    selection.turn_page(true, &session, &mut page);
    assert_eq!(selection.selected_id(), Some("trade_crate"));
    session.leave_all_pending().unwrap();
    selection.normalize(&session, &mut page);
    assert_eq!(selection.selected_id(), None);
    assert_eq!(page.index, 0);
}

#[test]
fn invalid_pending_placement_preserves_selection_and_rotation_until_a_successful_retry() {
    let data = GameData::load().unwrap();
    let mut session = pending_inventory(&data);
    let mut page = ManifestPage::default();
    let mut selection = InventorySelection::default();
    selection.normalize(&session, &mut page);
    selection.turn_page(true, &session, &mut page);
    assert!(selection.begin_move("trade_crate", &session));
    selection.rotate_move(&data);
    assert_eq!(selection.move_rotation(), Some(1));
    assert!(selection
        .place_move(&mut session, GridPosition::new(-1, 0), &data)
        .unwrap()
        .is_err());
    assert_eq!(selection.moving_id(), Some("trade_crate"));
    assert_eq!(selection.move_rotation(), Some(1));
    let pending = session
        .inventory_cargo()
        .find(|cargo| cargo.object_id == "trade_crate")
        .unwrap();
    assert_eq!(pending.status, CargoStatus::Pending);
    assert_eq!(pending.rotation, 0);
    let object = data.salvage_objects.get("trade_crate").unwrap();
    let (position, _) = session
        .ship_layout
        .first_fit("cargo:trade_crate", object.footprint.rotated(1), false)
        .unwrap();
    selection
        .place_move(&mut session, position, &data)
        .unwrap()
        .unwrap();
    assert_eq!(selection.moving_id(), None);
    assert_eq!(selection.selected_id(), Some("trade_crate"));
    let placed = session
        .inventory_cargo()
        .find(|cargo| cargo.object_id == "trade_crate")
        .unwrap();
    assert_eq!(placed.status, CargoStatus::Packed);
    assert_eq!(placed.rotation, 1);
}

#[test]
fn active_move_blocks_selection_and_paging_and_cancels_without_changing_packed_cargo() {
    let data = GameData::load().unwrap();
    let mut session = pending_inventory(&data);
    session.auto_place("trade_crate", &data).unwrap();
    let original_layout = session.ship_layout.clone();
    let original_cargo = session
        .inventory_cargo()
        .find(|cargo| cargo.object_id == "trade_crate")
        .unwrap()
        .clone();
    let mut page = ManifestPage::default();
    let mut selection = InventorySelection::default();
    selection.normalize(&session, &mut page);
    selection.turn_page(true, &session, &mut page);
    assert!(selection.begin_move("trade_crate", &session));
    selection.rotate_move(&data);
    selection.select("industrial_battery", &session, page);
    selection.turn_page(false, &session, &mut page);
    assert_eq!(selection.selected_id(), Some("trade_crate"));
    assert_eq!(page.index, 1);
    assert!(selection
        .place_move(&mut session, GridPosition::new(-1, 0), &data)
        .unwrap()
        .is_err());
    selection.cancel_move();
    assert_eq!(selection.moving_id(), None);
    assert_eq!(selection.move_rotation(), None);
    assert_eq!(session.ship_layout, original_layout);
    let cargo = session
        .inventory_cargo()
        .find(|cargo| cargo.object_id == "trade_crate")
        .unwrap();
    assert_eq!(cargo.position, original_cargo.position);
    assert_eq!(cargo.rotation, original_cargo.rotation);
    assert_eq!(cargo.status, original_cargo.status);
}

fn pending_inventory(data: &GameData) -> GameSession {
    let mut session = GameSession::new(data);
    session.begin_expedition("merchant_wreck", data).unwrap();
    session.expedition.as_mut().unwrap().cargo = [
        "industrial_battery",
        "navigation_computer",
        "medical_supplies",
        "trade_crate",
    ]
    .into_iter()
    .map(|id| CargoItem {
        object_id: id.to_owned(),
        status: CargoStatus::Pending,
        position: None,
        rotation: 0,
    })
    .collect();
    session
}
