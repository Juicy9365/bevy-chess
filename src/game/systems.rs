use std::collections::HashMap;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use chess::{BoardStatus, Color as ChessColor, Piece, Square};

use crate::board::{
    square_to_world_oriented, world_to_square_oriented, CaptureAnim, Crest, MoveAnim, PieceToken,
    Tile, TileOverlay,
};
use crate::theme;

use super::mechanics::{
    apply_diff, apply_piece_orientation, apply_tile_orientation, board_diff, choose_move,
    choose_move_with_promotion, clock_string, king_square, legal_targets, move_notation,
    needs_promotion_choice, promotion_action_at, reset_match, sidebar_action_at,
};
use super::state::{
    Ember, FlashState, GameSession, PromotionOption, PromotionPopup, SidebarButton,
    SidebarButtonAction, SidebarText, SidebarTextKind,
};

pub(crate) fn handle_mouse_clicks(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut session: ResMut<GameSession>,
    mut flash: ResMut<FlashState>,
    sidebar_buttons: Query<(&GlobalTransform, &Sprite, &SidebarButton)>,
    promotion_options: Query<(&GlobalTransform, &Sprite, &PromotionOption)>,
    mut piece_queries: ParamSet<(
        Query<(Entity, &PieceToken)>,
        Query<(Entity, &mut PieceToken, &mut Transform, Option<&Children>)>,
        Query<(&Tile, &mut Transform)>,
    )>,
    crest_q: Query<Entity, With<Crest>>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    if session.timeout_winner.is_some() || session.board.status() != BoardStatus::Ongoing {
        return;
    }

    let Ok(window) = windows.get_single() else {
        return;
    };
    let Ok((camera, camera_transform)) = camera_q.get_single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(world) = camera.viewport_to_world_2d(camera_transform, cursor) else {
        return;
    };

    if let Some((from, to)) = session.pending_promotion {
        if let Some(piece) = promotion_action_at(world, &promotion_options) {
            let Some(chosen_move) = choose_move_with_promotion(&session.board, from, to, piece)
            else {
                return;
            };
            let old_board = session.board;
            let lookup: HashMap<Square, Entity> = piece_queries
                .p0()
                .iter()
                .map(|(entity, token)| (token.square, entity))
                .collect();
            execute_move(
                &mut commands,
                &mut session,
                old_board,
                chosen_move,
                &lookup,
                &mut piece_queries.p1(),
                &crest_q,
            );
            session.pending_promotion = None;
        }
        return;
    }

    if let Some(action) = sidebar_action_at(world, &sidebar_buttons) {
        match action {
            SidebarButtonAction::Reset => {
                let flipped = session.board_flipped;
                let piece_entities: Vec<Entity> = piece_queries
                    .p0()
                    .iter()
                    .map(|(entity, _)| entity)
                    .collect();
                reset_match(&mut commands, &mut session, &piece_entities, flipped);
            }
            SidebarButtonAction::Flip => {
                session.board_flipped = !session.board_flipped;
                apply_tile_orientation(session.board_flipped, &mut piece_queries.p2());
                apply_piece_orientation(session.board_flipped, &mut piece_queries.p1());
            }
            SidebarButtonAction::Performance => {
                session.performance_mode = !session.performance_mode;
            }
        }
        return;
    }

    let Some(clicked_square) = world_to_square_oriented(world, session.board_flipped) else {
        return;
    };
    let clicked_piece = session
        .board
        .piece_on(clicked_square)
        .zip(session.board.color_on(clicked_square));

    if session.selected.is_none() {
        if let Some((_, color)) = clicked_piece {
            if color == session.board.side_to_move() {
                session.selected = Some(clicked_square);
                session.legal_targets = legal_targets(&session.board, clicked_square);
            }
        }
        return;
    }

    let selected = session.selected.unwrap_or(clicked_square);
    if selected == clicked_square {
        session.selected = None;
        session.legal_targets.clear();
        return;
    }

    if let Some((_, color)) = clicked_piece {
        if color == session.board.side_to_move() {
            session.selected = Some(clicked_square);
            session.legal_targets = legal_targets(&session.board, clicked_square);
            return;
        }
    }

    let old_board = session.board;
    if needs_promotion_choice(&session.board, selected, clicked_square) {
        session.pending_promotion = Some((selected, clicked_square));
        session.selected = None;
        session.legal_targets.clear();
        return;
    }

    let Some(chosen_move) = choose_move(&session.board, selected, clicked_square) else {
        flash.square = if session.board.checkers().popcnt() > 0 {
            king_square(&session.board, session.board.side_to_move()).or(Some(selected))
        } else {
            Some(selected)
        };
        flash.timer = 0.8;
        return;
    };

    let lookup: HashMap<Square, Entity> = piece_queries
        .p0()
        .iter()
        .map(|(entity, token)| (token.square, entity))
        .collect();
    execute_move(
        &mut commands,
        &mut session,
        old_board,
        chosen_move,
        &lookup,
        &mut piece_queries.p1(),
        &crest_q,
    );
}

pub(crate) fn handle_hotkeys(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
    crest_q: Query<Entity, With<Crest>>,
    mut transforms: ParamSet<(
        Query<(Entity, &PieceToken)>,
        Query<(&Tile, &mut Transform)>,
        Query<(Entity, &mut PieceToken, &mut Transform, Option<&Children>)>,
    )>,
) {
    if let Some((from, to)) = session.pending_promotion {
        let promotion = if keys.just_pressed(KeyCode::KeyQ) {
            Some(Piece::Queen)
        } else if keys.just_pressed(KeyCode::KeyR) {
            Some(Piece::Rook)
        } else if keys.just_pressed(KeyCode::KeyB) {
            Some(Piece::Bishop)
        } else if keys.just_pressed(KeyCode::KeyN) {
            Some(Piece::Knight)
        } else {
            None
        };

        if let Some(piece) = promotion {
            if let Some(chosen_move) = choose_move_with_promotion(&session.board, from, to, piece) {
                let old_board = session.board;
                let lookup: HashMap<Square, Entity> = transforms
                    .p0()
                    .iter()
                    .map(|(entity, token)| (token.square, entity))
                    .collect();
                execute_move(
                    &mut commands,
                    &mut session,
                    old_board,
                    chosen_move,
                    &lookup,
                    &mut transforms.p2(),
                    &crest_q,
                );
                session.pending_promotion = None;
            }
        }
        return;
    }

    if keys.just_pressed(KeyCode::KeyF) {
        session.board_flipped = !session.board_flipped;
        apply_tile_orientation(session.board_flipped, &mut transforms.p1());
        apply_piece_orientation(session.board_flipped, &mut transforms.p2());
        return;
    }

    if keys.just_pressed(KeyCode::KeyP) {
        session.performance_mode = !session.performance_mode;
        return;
    }

    if !(keys.just_pressed(KeyCode::KeyR) || keys.just_pressed(KeyCode::KeyN)) {
        return;
    }

    let flipped = session.board_flipped;
    let piece_entities: Vec<Entity> = transforms
        .p2()
        .iter_mut()
        .map(|(entity, _, _, _)| entity)
        .collect();
    reset_match(&mut commands, &mut session, &piece_entities, flipped);
    apply_tile_orientation(flipped, &mut transforms.p1());
    apply_piece_orientation(flipped, &mut transforms.p2());
}

pub(crate) fn tick_clock(time: Res<Time>, mut session: ResMut<GameSession>) {
    if !session.clock_started
        || session.timeout_winner.is_some()
        || session.board.status() != BoardStatus::Ongoing
    {
        return;
    }

    let delta = time.delta_secs();
    match session.board.side_to_move() {
        ChessColor::White => {
            session.white_seconds = (session.white_seconds - delta).max(0.0);
            if session.white_seconds <= 0.0 {
                session.timeout_winner = Some(ChessColor::Black);
            }
        }
        ChessColor::Black => {
            session.black_seconds = (session.black_seconds - delta).max(0.0);
            if session.black_seconds <= 0.0 {
                session.timeout_winner = Some(ChessColor::White);
            }
        }
    }
}

pub(crate) fn update_tile_overlays(
    time: Res<Time>,
    mut flash: ResMut<FlashState>,
    session: Res<GameSession>,
    tiles: Query<(&Tile, &Children)>,
    mut overlays: Query<&mut Sprite, With<TileOverlay>>,
) {
    if flash.timer > 0.0 {
        flash.timer -= time.delta_secs();
        if flash.timer <= 0.0 {
            flash.square = None;
        }
    }

    for (tile, children) in &tiles {
        let mut color = Color::NONE;

        if session.selected == Some(tile.square) {
            color = theme::SELECTED;
        } else if session.legal_targets.contains(&tile.square) {
            let occupied = session.board.color_on(tile.square);
            color = if occupied.is_some() {
                theme::CAPTURE
            } else {
                theme::LEGAL
            };
        }

        if flash.square == Some(tile.square) {
            let pulse = ((flash.timer * 26.0).sin().abs() * 0.5 + 0.25).clamp(0.15, 0.85);
            color = Color::srgba(0.85, 0.2, 0.18, pulse);
        }

        for child in children.iter() {
            if let Ok(mut sprite) = overlays.get_mut(*child) {
                sprite.color = color;
            }
        }
    }
}

pub(crate) fn animate_moving_pieces(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Transform, &mut MoveAnim), With<PieceToken>>,
) {
    for (entity, mut transform, mut anim) in &mut q {
        anim.timer.tick(time.delta());
        let t = anim.timer.fraction();
        let eased = t * t * (3.0 - 2.0 * t);
        let y_arc = (1.0 - (2.0 * eased - 1.0).powi(2)) * 12.0;
        transform.translation = anim.start.lerp(anim.end, eased) + Vec3::Y * y_arc;

        if anim.timer.finished() {
            transform.translation = anim.end;
            commands.entity(entity).remove::<MoveAnim>();
        }
    }
}

pub(crate) fn animate_captured_pieces(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Transform, &mut Sprite, &mut CaptureAnim)>,
) {
    for (entity, mut transform, mut sprite, mut capture) in &mut q {
        capture.timer.tick(time.delta());
        let t = capture.timer.fraction();
        transform.translation += capture.kick * time.delta_secs();
        transform.rotation = Quat::from_rotation_z(t * 4.8);
        let scale = 1.0 - t * 0.72;
        transform.scale = Vec3::splat(scale.max(0.18));
        sprite.color = sprite.color.with_alpha((1.0 - t * 1.35).max(0.0));

        if capture.timer.finished() {
            commands.entity(entity).despawn_recursive();
        }
    }
}

pub(crate) fn update_overlay_text(
    session: Res<GameSession>,
    mut q: Query<(&SidebarText, &mut Text2d)>,
) {
    if !session.is_changed() {
        return;
    }

    for (label, mut text) in &mut q {
        let value = match label.kind {
            SidebarTextKind::Turn => {
                let turn = if session.board.side_to_move() == ChessColor::White {
                    "White"
                } else {
                    "Black"
                };
                format!("Turn: {turn}")
            }
            SidebarTextKind::Status => {
                if let Some(winner) = session.timeout_winner {
                    if winner == ChessColor::White {
                        "Status: White wins on time".to_string()
                    } else {
                        "Status: Black wins on time".to_string()
                    }
                } else {
                    match session.board.status() {
                        BoardStatus::Ongoing => {
                            if session.board.checkers().popcnt() > 0 {
                                "Status: Check".to_string()
                            } else {
                                "Status: Ongoing".to_string()
                            }
                        }
                        BoardStatus::Stalemate => "Status: Stalemate".to_string(),
                        BoardStatus::Checkmate => "Status: Checkmate".to_string(),
                    }
                }
            }
            SidebarTextKind::WhiteClock => {
                format!("White Clock: {}", clock_string(session.white_seconds))
            }
            SidebarTextKind::BlackClock => {
                format!("Black Clock: {}", clock_string(session.black_seconds))
            }
            SidebarTextKind::Captures => format!(
                "Captured | White: {}  Black: {}",
                session.captured_by_white, session.captured_by_black
            ),
            SidebarTextKind::History => {
                let mut lines = String::from("Moves:\n");
                if session.move_history.is_empty() {
                    lines.push_str("(none)");
                } else {
                    for (idx, item) in session.move_history.iter().enumerate() {
                        lines.push_str(&format!("{:>2}. {item}\n", idx + 1));
                    }
                }
                lines
            }
            SidebarTextKind::Prompt => {
                if session.pending_promotion.is_some() {
                    "Promotion: press Q/R/B/N or click".to_string()
                } else if session.performance_mode {
                    "Performance mode enabled".to_string()
                } else {
                    "Keys: F flip, N reset, P perf".to_string()
                }
            }
        };
        **text = value;
    }
}

pub(crate) fn animate_embers(
    time: Res<Time>,
    session: Res<GameSession>,
    mut embers: Query<(&mut Transform, &mut Sprite, &mut Ember)>,
) {
    if session.performance_mode {
        for (_, mut sprite, _) in &mut embers {
            sprite.color = sprite.color.with_alpha(0.0);
        }
        return;
    }

    for (mut transform, mut sprite, mut ember) in &mut embers {
        ember.lifetime -= time.delta_secs();
        if ember.lifetime <= 0.0 {
            ember.lifetime = 8.0;
            transform.translation.y = -500.0;
            transform.translation.x *= -0.92;
        }
        transform.translation.x += ember.velocity.x * time.delta_secs();
        transform.translation.y += ember.velocity.y * time.delta_secs();

        if transform.translation.y > 520.0 {
            transform.translation.y = -500.0;
        }
        let pulse = (time.elapsed_secs() * 2.6 + transform.translation.x * 0.01).sin() * 0.08;
        sprite.color = sprite
            .color
            .with_alpha((sprite.color.alpha() + pulse).clamp(0.04, 0.32));
    }
}

pub(crate) fn sync_promotion_popup(
    mut commands: Commands,
    session: Res<GameSession>,
    existing: Query<Entity, With<PromotionPopup>>,
) {
    if session.pending_promotion.is_none() {
        for entity in &existing {
            commands.entity(entity).despawn_recursive();
        }
        return;
    }

    if !existing.is_empty() {
        return;
    }

    let (_, to) = session.pending_promotion.expect("checked above");
    let anchor = square_to_world_oriented(to, session.board_flipped);
    let panel_pos = Vec3::new(anchor.x + 72.0, anchor.y + 6.0, 8.5);

    commands
        .spawn((
            Sprite {
                color: Color::srgba(0.08, 0.08, 0.12, 0.94),
                custom_size: Some(Vec2::new(64.0, 166.0)),
                ..default()
            },
            Transform::from_translation(panel_pos),
            PromotionPopup,
        ))
        .with_children(|parent| {
            let choices = [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight];
            for (idx, piece) in choices.into_iter().enumerate() {
                let y = 52.0 - idx as f32 * 34.0;
                parent
                    .spawn((
                        Sprite {
                            color: Color::srgba(0.44, 0.24, 0.18, 0.88),
                            custom_size: Some(Vec2::new(44.0, 28.0)),
                            ..default()
                        },
                        Transform::from_translation(Vec3::new(0.0, y, 0.1)),
                        PromotionPopup,
                        PromotionOption { piece },
                    ))
                    .with_children(|child| {
                        child.spawn((
                            Text2d::new(match piece {
                                Piece::Queen => "Q",
                                Piece::Rook => "R",
                                Piece::Bishop => "B",
                                Piece::Knight => "N",
                                _ => "?",
                            }),
                            TextFont {
                                font_size: 17.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            Transform::from_translation(Vec3::new(0.0, 0.0, 0.1)),
                        ));
                    });
            }
        });
}

pub(crate) fn update_control_visuals(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    session: Res<GameSession>,
    mut sidebar_buttons: Query<
        (
            &GlobalTransform,
            &SidebarButton,
            &mut Sprite,
            &mut Transform,
        ),
        Without<PromotionOption>,
    >,
    mut promotion_buttons: Query<
        (
            &GlobalTransform,
            &PromotionOption,
            &mut Sprite,
            &mut Transform,
        ),
        Without<SidebarButton>,
    >,
) {
    let cursor_world = windows
        .get_single()
        .ok()
        .and_then(|window| window.cursor_position())
        .and_then(|cursor| {
            camera_q
                .get_single()
                .ok()
                .and_then(|(camera, tf)| camera.viewport_to_world_2d(tf, cursor).ok())
        });

    for (tf, button, mut sprite, mut transform) in &mut sidebar_buttons {
        let size = sprite.custom_size.unwrap_or(Vec2::ZERO);
        let hovered = cursor_world.is_some_and(|world| {
            let center = tf.translation().truncate();
            let min = center - size * 0.5;
            let max = center + size * 0.5;
            world.x >= min.x && world.x <= max.x && world.y >= min.y && world.y <= max.y
        });

        let pressed = hovered && buttons.pressed(MouseButton::Left);
        let base = if matches!(button.action, SidebarButtonAction::Performance)
            && session.performance_mode
        {
            Color::srgba(0.24, 0.44, 0.2, 0.94)
        } else {
            Color::srgba(0.58, 0.24, 0.17, 0.9)
        };
        sprite.color = if pressed {
            base.with_alpha(1.0)
        } else if hovered {
            base.with_alpha(0.96)
        } else {
            base
        };
        transform.scale = if pressed {
            Vec3::splat(0.97)
        } else if hovered {
            Vec3::splat(1.03)
        } else {
            Vec3::ONE
        };
    }

    for (tf, _button, mut sprite, mut transform) in &mut promotion_buttons {
        let size = sprite.custom_size.unwrap_or(Vec2::ZERO);
        let hovered = cursor_world.is_some_and(|world| {
            let center = tf.translation().truncate();
            let min = center - size * 0.5;
            let max = center + size * 0.5;
            world.x >= min.x && world.x <= max.x && world.y >= min.y && world.y <= max.y
        });

        let active = session.pending_promotion.is_some();
        sprite.color = if active {
            if hovered {
                Color::srgba(0.72, 0.3, 0.2, 0.95)
            } else {
                Color::srgba(0.44, 0.24, 0.18, 0.88)
            }
        } else {
            Color::srgba(0.32, 0.26, 0.22, 0.45)
        };
        transform.scale = if active && hovered {
            Vec3::splat(1.06)
        } else {
            Vec3::ONE
        };
    }
}

fn execute_move(
    commands: &mut Commands,
    session: &mut ResMut<GameSession>,
    old_board: chess::Board,
    chosen_move: chess::ChessMove,
    lookup: &HashMap<Square, Entity>,
    piece_query: &mut Query<(Entity, &mut PieceToken, &mut Transform, Option<&Children>)>,
    crest_q: &Query<Entity, With<Crest>>,
) {
    let new_board = old_board.make_move_new(chosen_move);
    let diff = board_diff(&old_board, &new_board);
    apply_diff(
        commands,
        lookup,
        piece_query,
        crest_q,
        &diff,
        session.board_flipped,
    );

    let capture_happened = diff
        .removed
        .iter()
        .any(|entry| entry.side != old_board.side_to_move());
    if capture_happened {
        if old_board.side_to_move() == ChessColor::White {
            session.captured_by_white += 1;
        } else {
            session.captured_by_black += 1;
        }
    }

    let notation = move_notation(
        chosen_move,
        capture_happened,
        new_board.status(),
        new_board.checkers().popcnt() > 0,
    );
    session.move_history.push(notation);
    if session.move_history.len() > 24 {
        let drop = session.move_history.len() - 24;
        session.move_history.drain(0..drop);
    }

    if !session.clock_started && old_board.side_to_move() == ChessColor::White {
        session.clock_started = true;
    }

    session.board = new_board;
    session.selected = None;
    session.legal_targets.clear();
}
