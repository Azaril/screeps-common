pub const ROOM_WIDTH: u8 = 50;
pub const ROOM_HEIGHT: u8 = 50;
pub const ROOM_BUILD_BORDER: u8 = 2;

/// Total number of tiles in a room (`ROOM_WIDTH * ROOM_HEIGHT`).
pub const ROOM_AREA: usize = ROOM_WIDTH as usize * ROOM_HEIGHT as usize;

/// Maximum valid coordinate value (`ROOM_WIDTH - 1`).
pub const ROOM_MAX: u8 = ROOM_WIDTH - 1;

/// Returns `true` if `(x, y)` is within room bounds (`0..ROOM_WIDTH`, `0..ROOM_HEIGHT`).
#[inline]
pub fn xy_in_bounds(x: i16, y: i16) -> bool {
    (0..ROOM_WIDTH as i16).contains(&x) && (0..ROOM_HEIGHT as i16).contains(&y)
}

/// Returns `true` if `(x, y)` is on the room border (row/col 0 or `ROOM_MAX`).
/// Border tiles are where exits can appear; structures other than roads cannot
/// be built on them.
#[inline]
pub fn xy_is_border(x: u8, y: u8) -> bool {
    x == 0 || x == ROOM_MAX || y == 0 || y == ROOM_MAX
}

/// Returns `true` if `(x, y)` is a buildable interior tile (not on the room border).
#[inline]
pub fn xy_is_interior(x: i16, y: i16) -> bool {
    (1..ROOM_MAX as i16).contains(&x) && (1..ROOM_MAX as i16).contains(&y)
}

/// Convert `(x, y)` to a flat index into a `ROOM_WIDTH * ROOM_HEIGHT` array.
#[inline]
pub fn xy_to_index(x: usize, y: usize) -> usize {
    y * ROOM_WIDTH as usize + x
}

/// Neighbor offsets for 8-directional movement.
pub const NEIGHBORS_8: [(i8, i8); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
];

/// Neighbor offsets for 4-directional (cardinal) movement.
pub const NEIGHBORS_4: [(i8, i8); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
