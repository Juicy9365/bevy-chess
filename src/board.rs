use bevy::prelude::*;
use chess::{Color as ChessColor, Piece, Square};

pub const TILE_SIZE: f32 = 94.0;
pub const HALF_BOARD: f32 = TILE_SIZE * 4.0;
pub const BOARD_BOTTOM_LEFT: Vec2 = Vec2::new(-HALF_BOARD, -HALF_BOARD);

#[derive(Component)]
pub struct Tile {
    pub square: Square,
}

#[derive(Component)]
pub struct TileOverlay;

#[derive(Component)]
pub struct PieceToken {
    pub square: Square,
    pub side: ChessColor,
    pub kind: Piece,
}

#[derive(Component)]
pub struct PieceGlow;

#[derive(Component)]
pub struct Crest;

#[derive(Component)]
pub struct MoveAnim {
    pub start: Vec3,
    pub end: Vec3,
    pub timer: Timer,
}

#[derive(Component)]
pub struct CaptureAnim {
    pub timer: Timer,
    pub kick: Vec3,
}

pub fn square_to_world_oriented(square: Square, flipped: bool) -> Vec3 {
    let file_idx = square.get_file().to_index() as f32;
    let rank_idx = square.get_rank().to_index() as f32;
    let (draw_file, draw_rank) = if flipped {
        (7.0 - file_idx, 7.0 - rank_idx)
    } else {
        (file_idx, rank_idx)
    };
    let x = BOARD_BOTTOM_LEFT.x + draw_file * TILE_SIZE + TILE_SIZE * 0.5;
    let y = BOARD_BOTTOM_LEFT.y + draw_rank * TILE_SIZE + TILE_SIZE * 0.5;
    Vec3::new(x, y, 4.0)
}

pub fn world_to_square_oriented(world: Vec2, flipped: bool) -> Option<Square> {
    let board_size = TILE_SIZE * 8.0;
    let px = world.x + board_size / 2.0;
    let py = world.y + board_size / 2.0;

    if !(0.0..board_size).contains(&px) || !(0.0..board_size).contains(&py) {
        return None;
    }

    let draw_file = (px / TILE_SIZE).floor() as usize;
    let draw_rank = (py / TILE_SIZE).floor() as usize;
    let (file_idx, rank_idx) = if flipped {
        (7 - draw_file, 7 - draw_rank)
    } else {
        (draw_file, draw_rank)
    };
    Some(Square::make_square(
        chess::Rank::from_index(rank_idx),
        chess::File::from_index(file_idx),
    ))
}

pub fn piece_z(side: ChessColor) -> f32 {
    match side {
        ChessColor::White => 5.0,
        ChessColor::Black => 5.1,
    }
}
