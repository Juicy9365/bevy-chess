mod mechanics;
mod setup;
mod state;
mod systems;

use bevy::prelude::*;
use state::{FlashState, GameSession};
use systems::{
    animate_captured_pieces, animate_embers, animate_moving_pieces, handle_hotkeys,
    handle_mouse_clicks, sync_promotion_popup, tick_clock, update_control_visuals,
    update_overlay_text, update_tile_overlays,
};

use setup::{setup_scene, spawn_embers, spawn_initial_pieces};

pub struct ChessGamePlugin;

impl Plugin for ChessGamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GameSession::default())
            .insert_resource(FlashState::default())
            .add_systems(Startup, (setup_scene, spawn_initial_pieces, spawn_embers))
            .add_systems(
                Update,
                (
                    handle_mouse_clicks,
                    handle_hotkeys,
                    sync_promotion_popup,
                    update_control_visuals,
                    tick_clock,
                    update_overlay_text,
                    update_tile_overlays,
                    animate_moving_pieces,
                    animate_captured_pieces,
                    animate_embers,
                ),
            );
    }
}
