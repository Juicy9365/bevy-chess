use bevy::prelude::*;
use chess::{Board, Color as ChessColor, Piece, Square};

#[derive(Resource)]
pub(crate) struct GameSession {
    pub(crate) board: Board,
    pub(crate) selected: Option<Square>,
    pub(crate) legal_targets: Vec<Square>,
    pub(crate) move_history: Vec<String>,
    pub(crate) white_seconds: f32,
    pub(crate) black_seconds: f32,
    pub(crate) clock_started: bool,
    pub(crate) timeout_winner: Option<ChessColor>,
    pub(crate) captured_by_white: u32,
    pub(crate) captured_by_black: u32,
    pub(crate) board_flipped: bool,
    pub(crate) performance_mode: bool,
    pub(crate) pending_promotion: Option<(Square, Square)>,
}

impl Default for GameSession {
    fn default() -> Self {
        Self {
            board: Board::default(),
            selected: None,
            legal_targets: Vec::new(),
            move_history: Vec::new(),
            white_seconds: 30.0 * 60.0,
            black_seconds: 30.0 * 60.0,
            clock_started: false,
            timeout_winner: None,
            captured_by_white: 0,
            captured_by_black: 0,
            board_flipped: false,
            performance_mode: false,
            pending_promotion: None,
        }
    }
}

impl GameSession {
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }
}

#[derive(Resource, Default)]
pub(crate) struct FlashState {
    pub(crate) square: Option<Square>,
    pub(crate) timer: f32,
}

#[derive(Component)]
pub(crate) struct Ember {
    pub(crate) velocity: Vec2,
    pub(crate) lifetime: f32,
}

#[derive(Component)]
pub(crate) struct SidebarText {
    pub(crate) kind: SidebarTextKind,
}

#[derive(Clone, Copy)]
pub(crate) enum SidebarTextKind {
    Turn,
    Status,
    WhiteClock,
    BlackClock,
    Captures,
    History,
    Prompt,
}

#[derive(Component)]
pub(crate) struct SidebarButton {
    pub(crate) action: SidebarButtonAction,
}

#[derive(Clone, Copy)]
pub(crate) enum SidebarButtonAction {
    Reset,
    Flip,
    Performance,
}

#[derive(Component)]
pub(crate) struct PromotionOption {
    pub(crate) piece: Piece,
}

#[derive(Component)]
pub(crate) struct PromotionPopup;
