use bevy::prelude::*;
use chess::{Color as ChessColor, Piece, Square, ALL_SQUARES};

use crate::board::{
    piece_z, square_to_world_oriented, Crest, PieceGlow, PieceToken, Tile, TileOverlay, TILE_SIZE,
};
use crate::theme;

use super::state::{
    Ember, GameSession, SidebarButton, SidebarButtonAction, SidebarText, SidebarTextKind,
};

pub(crate) fn setup_scene(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn(Sprite {
        color: theme::BORDER,
        custom_size: Some(Vec2::splat(TILE_SIZE * 8.0 + 20.0)),
        ..default()
    });

    for square in ALL_SQUARES {
        let file_idx = square.get_file().to_index();
        let rank_idx = square.get_rank().to_index();
        let light = (file_idx + rank_idx) % 2 == 0;
        let base_color = if light {
            theme::BOARD_LIGHT
        } else {
            theme::BOARD_DARK
        };

        commands
            .spawn((
                Sprite {
                    color: base_color,
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    ..default()
                },
                Transform::from_translation(square_to_world_oriented(square, false).with_z(1.0)),
                Tile { square },
            ))
            .with_children(|parent| {
                parent.spawn((
                    Sprite {
                        color: Color::NONE,
                        custom_size: Some(Vec2::splat(TILE_SIZE)),
                        ..default()
                    },
                    Transform::from_translation(Vec3::new(0.0, 0.0, 0.2)),
                    TileOverlay,
                ));
            });
    }

    commands.spawn((
        Sprite {
            color: theme::PANEL_BG,
            custom_size: Some(Vec2::new(380.0, 870.0)),
            ..default()
        },
        Transform::from_translation(Vec3::new(620.0, 0.0, 0.4)),
    ));

    commands.spawn((
        Sprite {
            color: Color::srgba(0.84, 0.41, 0.28, 0.2),
            custom_size: Some(Vec2::new(300.0, 1.0)),
            ..default()
        },
        Transform::from_translation(Vec3::new(620.0, 330.0, 0.45)),
    ));
    commands.spawn((
        Sprite {
            color: Color::srgba(0.84, 0.41, 0.28, 0.2),
            custom_size: Some(Vec2::new(300.0, 1.0)),
            ..default()
        },
        Transform::from_translation(Vec3::new(620.0, 84.0, 0.45)),
    ));

    spawn_sidebar_text(
        &mut commands,
        "Turn: White",
        25.0,
        Vec3::new(620.0, 404.0, 0.6),
        SidebarTextKind::Turn,
    );
    spawn_sidebar_text(
        &mut commands,
        "Status: Ongoing",
        20.0,
        Vec3::new(620.0, 370.0, 0.6),
        SidebarTextKind::Status,
    );
    spawn_sidebar_text(
        &mut commands,
        "White Clock: 30:00",
        19.0,
        Vec3::new(620.0, 306.0, 0.6),
        SidebarTextKind::WhiteClock,
    );
    spawn_sidebar_text(
        &mut commands,
        "Black Clock: 30:00",
        19.0,
        Vec3::new(620.0, 278.0, 0.6),
        SidebarTextKind::BlackClock,
    );
    spawn_sidebar_text(
        &mut commands,
        "Captured | White: 0  Black: 0",
        17.0,
        Vec3::new(620.0, 242.0, 0.6),
        SidebarTextKind::Captures,
    );
    spawn_sidebar_text(
        &mut commands,
        "Moves:\n(none)",
        15.5,
        Vec3::new(620.0, -120.0, 0.6),
        SidebarTextKind::History,
    );
    spawn_sidebar_text(
        &mut commands,
        "",
        14.0,
        Vec3::new(620.0, 48.0, 0.6),
        SidebarTextKind::Prompt,
    );

    spawn_sidebar_button(
        &mut commands,
        Vec3::new(620.0, 188.0, 0.55),
        "Reset",
        SidebarButtonAction::Reset,
    );
    spawn_sidebar_button(
        &mut commands,
        Vec3::new(620.0, 146.0, 0.55),
        "Flip",
        SidebarButtonAction::Flip,
    );
    spawn_sidebar_button(
        &mut commands,
        Vec3::new(620.0, 104.0, 0.55),
        "Perf: Off",
        SidebarButtonAction::Performance,
    );
}

pub(crate) fn spawn_initial_pieces(mut commands: Commands, session: Res<GameSession>) {
    for square in ALL_SQUARES {
        if let (Some(kind), Some(side)) = (
            session.board.piece_on(square),
            session.board.color_on(square),
        ) {
            spawn_piece_entity(&mut commands, square, side, kind, session.board_flipped);
        }
    }
}

pub(crate) fn spawn_embers(mut commands: Commands) {
    for i in 0..18 {
        let phase = i as f32;
        let x = -540.0 + (phase * 39.0).sin() * 520.0;
        let y = -470.0 + (phase * 57.0).cos() * 420.0;
        let vx = (phase * 0.37).cos() * 5.0;
        let vy = 11.0 + (phase * 0.51).sin().abs() * 10.0;
        let alpha = 0.06 + (phase * 0.93).sin().abs() * 0.10;

        commands.spawn((
            Sprite {
                color: Color::srgba(1.0, 0.42, 0.24, alpha),
                custom_size: Some(Vec2::splat(5.0 + (phase % 3.0))),
                ..default()
            },
            Transform::from_translation(Vec3::new(x, y, 0.3)),
            Ember {
                velocity: Vec2::new(vx, vy),
                lifetime: 5.0 + (phase * 0.43).sin().abs() * 4.0,
            },
        ));
    }
}

pub(crate) fn spawn_piece_entity(
    commands: &mut Commands,
    square: Square,
    side: ChessColor,
    kind: Piece,
    flipped: bool,
) -> Entity {
    let base_color = if side == ChessColor::White {
        theme::WHITE_PIECE
    } else {
        theme::BLACK_PIECE
    };

    let glow = if side == ChessColor::White {
        theme::ACCENT_WHITE
    } else {
        theme::ACCENT_BLACK
    };

    let root = commands
        .spawn((
            Sprite {
                color: base_color,
                custom_size: Some(piece_base_size(kind)),
                ..default()
            },
            Transform::from_translation(
                square_to_world_oriented(square, flipped).with_z(piece_z(side)),
            ),
            PieceToken { square, side, kind },
        ))
        .id();

    commands.entity(root).with_children(|parent| {
        parent.spawn((
            Sprite {
                color: glow.with_alpha(0.18),
                custom_size: Some(Vec2::splat(72.0)),
                ..default()
            },
            Transform::from_translation(Vec3::new(0.0, 0.0, -0.1)),
            PieceGlow,
        ));

        for (offset, size) in crest_layout(kind) {
            parent.spawn((
                Sprite {
                    color: if side == ChessColor::White {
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

    root
}

pub(crate) fn crest_layout(kind: Piece) -> Vec<(Vec2, Vec2)> {
    match kind {
        Piece::Pawn => vec![(Vec2::ZERO, Vec2::new(12.0, 12.0))],
        Piece::Knight => vec![
            (Vec2::new(-8.0, -4.0), Vec2::new(10.0, 10.0)),
            (Vec2::new(8.0, 4.0), Vec2::new(10.0, 10.0)),
        ],
        Piece::Bishop => vec![
            (Vec2::new(0.0, -12.0), Vec2::new(8.0, 8.0)),
            (Vec2::new(0.0, 0.0), Vec2::new(8.0, 8.0)),
            (Vec2::new(0.0, 12.0), Vec2::new(8.0, 8.0)),
        ],
        Piece::Rook => vec![
            (Vec2::new(-10.0, -10.0), Vec2::new(8.0, 8.0)),
            (Vec2::new(10.0, -10.0), Vec2::new(8.0, 8.0)),
            (Vec2::new(-10.0, 10.0), Vec2::new(8.0, 8.0)),
            (Vec2::new(10.0, 10.0), Vec2::new(8.0, 8.0)),
        ],
        Piece::Queen => vec![
            (Vec2::new(0.0, 0.0), Vec2::new(8.0, 8.0)),
            (Vec2::new(-12.0, 0.0), Vec2::new(8.0, 8.0)),
            (Vec2::new(12.0, 0.0), Vec2::new(8.0, 8.0)),
            (Vec2::new(0.0, 12.0), Vec2::new(8.0, 8.0)),
            (Vec2::new(0.0, -12.0), Vec2::new(8.0, 8.0)),
        ],
        Piece::King => vec![
            (Vec2::new(0.0, 12.0), Vec2::new(18.0, 5.0)),
            (Vec2::new(0.0, 4.0), Vec2::new(6.0, 16.0)),
            (Vec2::new(0.0, -10.0), Vec2::new(10.0, 10.0)),
        ],
    }
}

fn piece_base_size(kind: Piece) -> Vec2 {
    match kind {
        Piece::Pawn => Vec2::new(42.0, 48.0),
        Piece::Knight => Vec2::new(52.0, 62.0),
        Piece::Bishop => Vec2::new(46.0, 60.0),
        Piece::Rook => Vec2::new(50.0, 56.0),
        Piece::Queen => Vec2::new(54.0, 66.0),
        Piece::King => Vec2::new(56.0, 70.0),
    }
}

fn spawn_sidebar_text(
    commands: &mut Commands,
    value: &str,
    size: f32,
    translation: Vec3,
    kind: SidebarTextKind,
) {
    commands.spawn((
        Text2d::new(value),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(theme::WHITE_PIECE),
        Transform::from_translation(translation),
        SidebarText { kind },
    ));
}

fn spawn_sidebar_button(
    commands: &mut Commands,
    translation: Vec3,
    label: &str,
    action: SidebarButtonAction,
) {
    commands
        .spawn((
            Sprite {
                color: Color::srgba(0.58, 0.24, 0.17, 0.9),
                custom_size: Some(Vec2::new(210.0, 34.0)),
                ..default()
            },
            Transform::from_translation(translation),
            SidebarButton { action },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text2d::new(label),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Transform::from_translation(Vec3::new(0.0, 0.0, 0.1)),
            ));
        });
}
