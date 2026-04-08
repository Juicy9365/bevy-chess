use std::collections::HashMap;

use bevy::prelude::*;
use chess::{
    Board, BoardStatus, ChessMove, Color as ChessColor, MoveGen, Piece, Square, ALL_SQUARES,
};

use crate::board::{
    piece_z, square_to_world_oriented, CaptureAnim, Crest, MoveAnim, PieceToken, Tile,
};

use super::setup::{crest_layout, spawn_piece_entity};
use super::state::{GameSession, PromotionOption, SidebarButton, SidebarButtonAction};

#[derive(Clone, Copy)]
pub(crate) struct PieceSnapshot {
    pub(crate) square: Square,
    pub(crate) side: ChessColor,
    pub(crate) kind: Piece,
}

pub(crate) struct BoardDiff {
    pub(crate) removed: Vec<PieceSnapshot>,
    pub(crate) added: Vec<PieceSnapshot>,
    pub(crate) moved: Vec<(PieceSnapshot, PieceSnapshot)>,
}

pub(crate) fn legal_targets(board: &Board, from: Square) -> Vec<Square> {
    MoveGen::new_legal(board)
        .filter(|mv| mv.get_source() == from)
        .map(|mv| mv.get_dest())
        .collect()
}

pub(crate) fn choose_move(board: &Board, from: Square, to: Square) -> Option<ChessMove> {
    let matches = matching_moves(board, from, to);

    if matches.is_empty() {
        return None;
    }
    if matches.len() == 1 {
        return matches.first().copied();
    }

    matches
        .into_iter()
        .find(|mv| mv.get_promotion() == Some(Piece::Queen))
}

pub(crate) fn choose_move_with_promotion(
    board: &Board,
    from: Square,
    to: Square,
    promotion: Piece,
) -> Option<ChessMove> {
    matching_moves(board, from, to)
        .into_iter()
        .find(|mv| mv.get_promotion() == Some(promotion))
}

pub(crate) fn needs_promotion_choice(board: &Board, from: Square, to: Square) -> bool {
    matching_moves(board, from, to)
        .iter()
        .any(|mv| mv.get_promotion().is_some())
}

pub(crate) fn king_square(board: &Board, side: ChessColor) -> Option<Square> {
    ALL_SQUARES
        .into_iter()
        .find(|sq| board.piece_on(*sq) == Some(Piece::King) && board.color_on(*sq) == Some(side))
}

pub(crate) fn board_diff(old: &Board, new: &Board) -> BoardDiff {
    let mut removed = Vec::new();
    let mut added = Vec::new();

    for square in ALL_SQUARES {
        let old_piece = old.piece_on(square).zip(old.color_on(square));
        let new_piece = new.piece_on(square).zip(new.color_on(square));

        if old_piece == new_piece {
            continue;
        }

        if let Some((kind, side)) = old_piece {
            removed.push(PieceSnapshot { square, side, kind });
        }
        if let Some((kind, side)) = new_piece {
            added.push(PieceSnapshot { square, side, kind });
        }
    }

    let mut working_removed = removed.clone();
    let mut moved = Vec::new();
    for add in added.clone() {
        let exact = working_removed
            .iter()
            .position(|r| r.side == add.side && r.kind == add.kind);
        let fallback = working_removed.iter().position(|r| r.side == add.side);

        if let Some(index) = exact.or(fallback) {
            let remove = working_removed.remove(index);
            moved.push((remove, add));
        }
    }

    BoardDiff {
        removed,
        added,
        moved,
    }
}

pub(crate) fn apply_diff(
    commands: &mut Commands,
    lookup: &HashMap<Square, Entity>,
    piece_edit: &mut Query<(Entity, &mut PieceToken, &mut Transform, Option<&Children>)>,
    crest_q: &Query<Entity, With<Crest>>,
    diff: &BoardDiff,
    flipped: bool,
) {
    for (from, to) in &diff.moved {
        let Some(entity) = lookup.get(&from.square).copied() else {
            continue;
        };
        if let Ok((_, mut token, mut transform, children)) = piece_edit.get_mut(entity) {
            token.square = to.square;
            if token.kind != to.kind {
                token.kind = to.kind;
                if let Some(children) = children {
                    for child in children {
                        if crest_q.get(*child).is_ok() {
                            commands.entity(*child).despawn_recursive();
                        }
                    }
                }
                commands.entity(entity).with_children(|parent| {
                    for (offset, size) in crest_layout(to.kind) {
                        parent.spawn((
                            Sprite {
                                color: if token.side == ChessColor::White {
                                    Color::srgba(0.25, 0.2, 0.16, 0.75)
                                } else {
                                    Color::srgba(0.95, 0.85, 0.76, 0.72)
                                },
                                custom_size: Some(size),
                                ..default()
                            },
                            Transform::from_translation(offset.extend(0.1)),
                            Crest,
                        ));
                    }
                });
            }

            let start = transform.translation;
            let end = square_to_world_oriented(to.square, flipped).with_z(piece_z(to.side));
            transform.translation = start;
            commands.entity(entity).insert(MoveAnim {
                start,
                end,
                timer: Timer::from_seconds(0.3, TimerMode::Once),
            });
        }
    }

    let moved_from: Vec<Square> = diff.moved.iter().map(|(from, _)| from.square).collect();
    let moved_to: Vec<Square> = diff.moved.iter().map(|(_, to)| to.square).collect();

    for removed in &diff.removed {
        if moved_from.contains(&removed.square) {
            continue;
        }
        let Some(entity) = lookup.get(&removed.square).copied() else {
            continue;
        };
        if piece_edit.get_mut(entity).is_ok() {
            commands.entity(entity).insert(CaptureAnim {
                timer: Timer::from_seconds(0.9, TimerMode::Once),
                kick: Vec3::new(96.0, 120.0, 0.0),
            });
        }
    }

    for added in &diff.added {
        if moved_to.contains(&added.square) {
            continue;
        }
        spawn_piece_entity(commands, added.square, added.side, added.kind, flipped);
    }
}

pub(crate) fn reset_match(
    commands: &mut Commands,
    session: &mut ResMut<GameSession>,
    piece_entities: &[Entity],
    flipped: bool,
) {
    session.reset();
    session.board_flipped = flipped;
    for entity in piece_entities {
        commands.entity(*entity).despawn_recursive();
    }
    for square in ALL_SQUARES {
        if let (Some(kind), Some(side)) = (
            session.board.piece_on(square),
            session.board.color_on(square),
        ) {
            spawn_piece_entity(commands, square, side, kind, session.board_flipped);
        }
    }
}

pub(crate) fn apply_tile_orientation(
    flipped: bool,
    tile_transforms: &mut Query<(&Tile, &mut Transform)>,
) {
    for (tile, mut transform) in tile_transforms.iter_mut() {
        transform.translation = square_to_world_oriented(tile.square, flipped).with_z(1.0);
    }
}

pub(crate) fn apply_piece_orientation(
    flipped: bool,
    piece_transforms: &mut Query<(Entity, &mut PieceToken, &mut Transform, Option<&Children>)>,
) {
    for (_, token, mut transform, _) in piece_transforms.iter_mut() {
        transform.translation =
            square_to_world_oriented(token.square, flipped).with_z(piece_z(token.side));
    }
}

pub(crate) fn sidebar_action_at(
    world: Vec2,
    buttons: &Query<(&GlobalTransform, &Sprite, &SidebarButton)>,
) -> Option<SidebarButtonAction> {
    for (transform, sprite, button) in buttons.iter() {
        if contains_point(world, transform, sprite) {
            return Some(button.action);
        }
    }
    None
}

pub(crate) fn promotion_action_at(
    world: Vec2,
    buttons: &Query<(&GlobalTransform, &Sprite, &PromotionOption)>,
) -> Option<Piece> {
    for (transform, sprite, button) in buttons.iter() {
        if contains_point(world, transform, sprite) {
            return Some(button.piece);
        }
    }
    None
}

fn contains_point(world: Vec2, transform: &GlobalTransform, sprite: &Sprite) -> bool {
    let size = sprite.custom_size.unwrap_or(Vec2::ZERO);
    let center = transform.translation().truncate();
    let min = center - size * 0.5;
    let max = center + size * 0.5;
    world.x >= min.x && world.x <= max.x && world.y >= min.y && world.y <= max.y
}

fn matching_moves(board: &Board, from: Square, to: Square) -> Vec<ChessMove> {
    MoveGen::new_legal(board)
        .filter(|mv| mv.get_source() == from && mv.get_dest() == to)
        .collect()
}

pub(crate) fn move_notation(
    mv: ChessMove,
    capture: bool,
    status: BoardStatus,
    check: bool,
) -> String {
    let source = format!("{}", mv.get_source()).to_lowercase();
    let dest = format!("{}", mv.get_dest()).to_lowercase();
    let separator = if capture { "x" } else { "-" };
    let mut text = format!("{source}{separator}{dest}");
    if let Some(promo) = mv.get_promotion() {
        text.push_str(&format!("={}", piece_letter(promo)));
    }
    if status == BoardStatus::Checkmate {
        text.push('#');
    } else if check {
        text.push('+');
    }
    text
}

pub(crate) fn clock_string(seconds: f32) -> String {
    let clamped = seconds.max(0.0).floor() as i32;
    let mins = clamped / 60;
    let secs = clamped % 60;
    format!("{mins:02}:{secs:02}")
}

fn piece_letter(piece: Piece) -> &'static str {
    match piece {
        Piece::Pawn => "P",
        Piece::Knight => "N",
        Piece::Bishop => "B",
        Piece::Rook => "R",
        Piece::Queen => "Q",
        Piece::King => "K",
    }
}
