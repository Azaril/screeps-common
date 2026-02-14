use crate::constants::*;
use serde::*;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
#[repr(transparent)]
pub struct Location {
    packed: u16,
}

impl Location {
    pub fn from_coords(x: u32, y: u32) -> Self {
        Location {
            packed: ((x << 8) | y) as u16,
        }
    }

    /// Construct from `u8` coordinates (convenience over `from_coords`).
    #[inline]
    pub fn from_xy(x: u8, y: u8) -> Self {
        Location {
            packed: ((x as u16) << 8) | y as u16,
        }
    }

    #[inline]
    pub fn x(self) -> u8 {
        ((self.packed >> 8) & 0xFF) as u8
    }

    #[inline]
    pub fn y(self) -> u8 {
        (self.packed & 0xFF) as u8
    }

    #[inline]
    pub fn packed_repr(self) -> u16 {
        self.packed
    }

    #[inline]
    pub fn from_packed(packed: u16) -> Self {
        Location { packed }
    }

    /// Returns `true` if this location is on the room border (row/col 0 or
    /// `ROOM_MAX`). Border tiles are where exits can appear.
    #[inline]
    pub fn is_border(self) -> bool {
        xy_is_border(self.x(), self.y())
    }

    /// Returns `true` if this location is a buildable interior tile (not on
    /// the room border).
    #[inline]
    pub fn is_interior(self) -> bool {
        xy_is_interior(self.x() as i16, self.y() as i16)
    }

    /// Offset by `(dx, dy)`, returning `None` if the result is out of bounds.
    ///
    /// Replaces the common pattern:
    /// ```ignore
    /// let nx = x as i16 + dx as i16;
    /// let ny = y as i16 + dy as i16;
    /// if xy_in_bounds(nx, ny) { ... }
    /// ```
    #[inline]
    pub fn checked_add(self, dx: i8, dy: i8) -> Option<Location> {
        let nx = self.x() as i16 + dx as i16;
        let ny = self.y() as i16 + dy as i16;
        if xy_in_bounds(nx, ny) {
            Some(Location::from_xy(nx as u8, ny as u8))
        } else {
            None
        }
    }

    /// Convert to a flat array index (`y * ROOM_WIDTH + x`).
    #[inline]
    pub fn to_index(self) -> usize {
        xy_to_index(self.x() as usize, self.y() as usize)
    }

    /// Return an iterator over all valid 8-directional neighbors of this
    /// location. Out-of-bounds neighbors (at room edges) are silently
    /// excluded, so the caller never needs manual bounds checks.
    #[inline]
    pub fn neighbors(self) -> impl Iterator<Item = Location> {
        NEIGHBORS_8
            .iter()
            .filter_map(move |&(dx, dy)| self.checked_add(dx, dy))
    }

    pub fn distance_to(self, other: Self) -> u8 {
        let dx = (self.x() as i8) - (other.x() as i8);
        let dy = (self.y() as i8) - (other.y() as i8);

        dx.abs().max(dy.abs()) as u8
    }

    pub fn distance_to_xy(self, x: i8, y: i8) -> u8 {
        let dx = (self.x() as i8) - x;
        let dy = (self.y() as i8) - y;

        dx.abs().max(dy.abs()) as u8
    }
}

// --- screeps-game-api conversions (behind "screeps" feature) ---

#[cfg(feature = "screeps")]
impl Location {
    /// Convert to a `screeps::local::RoomXY`.
    pub fn to_room_xy(self) -> screeps::local::RoomXY {
        // SAFETY: We trust that Location values are always in 0..50 range
        unsafe { screeps::local::RoomXY::unchecked_new(self.x(), self.y()) }
    }
}

#[cfg(feature = "screeps")]
impl From<screeps::local::RoomXY> for Location {
    fn from(xy: screeps::local::RoomXY) -> Self {
        Location::from_xy(xy.x.u8(), xy.y.u8())
    }
}

#[cfg(feature = "screeps")]
impl From<Location> for screeps::local::RoomXY {
    fn from(loc: Location) -> Self {
        loc.to_room_xy()
    }
}

// --- Serde ---

impl Serialize for Location {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.packed_repr().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Location {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        u16::deserialize(deserializer).map(Location::from_packed)
    }
}
